import Foundation

public enum ProfileImportMode: Equatable, Sendable {
    case merge
    case replaceAll
}

public enum ProfilePortabilityError: Error, LocalizedError, Equatable {
    case fileTooLarge(actual: Int, maximum: Int)
    case invalidJSON(String)
    case unsupportedSchemaVersion(Int)
    case validationFailed(String)
    case exceedsMaximumProfiles(total: Int, maximum: Int)

    public var errorDescription: String? {
        switch self {
        case let .fileTooLarge(actual, maximum):
            return "Import file is \(actual) bytes; maximum allowed is \(maximum) bytes."
        case let .invalidJSON(details):
            return "Could not read profile JSON: \(details)"
        case let .unsupportedSchemaVersion(version):
            return "Unsupported profile schema version \(version) (supported \(ProfileBundle.legacySchemaVersion)...\(ProfileBundle.currentSchemaVersion))."
        case let .validationFailed(details):
            return "Imported profile failed safety validation: \(details)"
        case let .exceedsMaximumProfiles(total, maximum):
            return "Import would result in \(total) profiles; maximum allowed is \(maximum)."
        }
    }
}

public struct ProfileImportResult: Equatable, Sendable {
    public let bundle: ProfileBundle
    public let importedCount: Int
    public let warnings: [String]

    public init(bundle: ProfileBundle, importedCount: Int, warnings: [String]) {
        self.bundle = bundle
        self.importedCount = importedCount
        self.warnings = warnings
    }
}

public enum ProfilePortability {
    private static func makeEncoder() -> JSONEncoder {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        return encoder
    }

    public static func exportBundleData(_ bundle: ProfileBundle) throws -> Data {
        try makeEncoder().encode(bundle)
    }

    public static func exportProfileData(_ profile: MouseProfile) throws -> Data {
        let singleBundle = ProfileBundle(
            selectedProfileID: profile.id,
            profiles: [profile],
            schemaVersion: ProfileBundle.currentSchemaVersion
        )
        return try makeEncoder().encode(singleBundle)
    }

    public static func importBundle(
        from data: Data,
        into existing: ProfileBundle,
        mode: ProfileImportMode,
        fileManager: FileManager = .default
    ) throws -> ProfileImportResult {
        guard data.count <= ProfileSafetyLimits.maximumFileBytes else {
            throw ProfilePortabilityError.fileTooLarge(
                actual: data.count,
                maximum: ProfileSafetyLimits.maximumFileBytes
            )
        }

        let decoded: ProfileBundle
        do {
            decoded = try JSONDecoder().decode(ProfileBundle.self, from: data)
        } catch {
            throw ProfilePortabilityError.invalidJSON(error.localizedDescription)
        }

        guard decoded.schemaVersion >= ProfileBundle.legacySchemaVersion,
              decoded.schemaVersion <= ProfileBundle.currentSchemaVersion else {
            throw ProfilePortabilityError.unsupportedSchemaVersion(decoded.schemaVersion)
        }

        var sanitizedImportedProfiles = decoded.profiles
        var warnings: [String] = []
        var disabledRemapperCount = 0

        for index in sanitizedImportedProfiles.indices {
            sanitizedImportedProfiles[index].migrateButton2Alias()
            if sanitizedImportedProfiles[index].remapperEnabled {
                sanitizedImportedProfiles[index].remapperEnabled = false
                disabledRemapperCount += 1
            }
        }

        if disabledRemapperCount > 0 {
            warnings.append(
                "Software remapping was turned off on \(disabledRemapperCount) imported profile(s) for safety; re-enable and arm manually if desired."
            )
        }

        let candidateBundle: ProfileBundle
        switch mode {
        case .replaceAll:
            let selectedID: UUID?
            if let decodedSelected = decoded.selectedProfileID,
               sanitizedImportedProfiles.contains(where: { $0.id == decodedSelected }) {
                selectedID = decodedSelected
            } else {
                selectedID = sanitizedImportedProfiles.first?.id
            }
            candidateBundle = ProfileBundle(
                selectedProfileID: selectedID,
                profiles: sanitizedImportedProfiles,
                schemaVersion: ProfileBundle.currentSchemaVersion
            )

        case .merge:
            guard !sanitizedImportedProfiles.isEmpty else {
                throw ProfilePortabilityError.validationFailed(
                    ProfileSafetyValidationError.invalidProfileCount(0).localizedDescription
                )
            }
            let totalCount = existing.profiles.count + sanitizedImportedProfiles.count
            guard totalCount <= ProfileSafetyLimits.maximumProfiles else {
                throw ProfilePortabilityError.exceedsMaximumProfiles(
                    total: totalCount,
                    maximum: ProfileSafetyLimits.maximumProfiles
                )
            }

            var existingIDs = Set(existing.profiles.map(\.id))
            var mergedImported: [MouseProfile] = []
            for var profile in sanitizedImportedProfiles {
                if existingIDs.contains(profile.id) || mergedImported.contains(where: { $0.id == profile.id }) {
                    profile.id = UUID()
                }
                existingIDs.insert(profile.id)
                mergedImported.append(profile)
            }

            candidateBundle = ProfileBundle(
                selectedProfileID: mergedImported.first?.id ?? existing.selectedProfileID,
                profiles: existing.profiles + mergedImported,
                schemaVersion: ProfileBundle.currentSchemaVersion
            )
        }

        let validated: (bundle: ProfileBundle, repairWarnings: [String])
        do {
            validated = try ProfileSafetyValidator.validateAndRepair(candidateBundle, fileManager: fileManager)
        } catch {
            throw ProfilePortabilityError.validationFailed(error.localizedDescription)
        }

        return ProfileImportResult(
            bundle: validated.bundle,
            importedCount: sanitizedImportedProfiles.count,
            warnings: warnings + validated.repairWarnings
        )
    }
}
