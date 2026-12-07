import Foundation

public struct BatterySample: Identifiable, Equatable, Sendable {
    public let id: UUID
    public let timestamp: Date
    public let percent: Int
    public let isCharging: Bool

    public init(id: UUID = UUID(), timestamp: Date, percent: Int, isCharging: Bool) {
        self.id = id
        self.timestamp = timestamp
        self.percent = percent
        self.isCharging = isCharging
    }
}

public struct BatteryHistoryStore: Equatable, Sendable {
    public static let defaultMaxSamples = 60
    public static let defaultMinimumUnchangedInterval: TimeInterval = 60
    public static let minimumDrainEstimateSpanSeconds: TimeInterval = 300

    public let maxSamples: Int
    public let minimumUnchangedInterval: TimeInterval
    public private(set) var samples: [BatterySample] = []

    public init(
        maxSamples: Int = defaultMaxSamples,
        minimumUnchangedInterval: TimeInterval = defaultMinimumUnchangedInterval,
        samples: [BatterySample] = []
    ) {
        self.maxSamples = max(1, maxSamples)
        self.minimumUnchangedInterval = max(0, minimumUnchangedInterval)
        self.samples = Array(samples.suffix(self.maxSamples))
    }

    public mutating func record(percent: Int, isCharging: Bool, at date: Date = Date()) {
        let clamped = min(max(percent, 0), 100)
        if let last = samples.last {
            let unchanged = last.percent == clamped && last.isCharging == isCharging
            let elapsed = date.timeIntervalSince(last.timestamp)
            if unchanged && elapsed < minimumUnchangedInterval {
                return
            }
        }
        samples.append(BatterySample(timestamp: date, percent: clamped, isCharging: isCharging))
        if samples.count > maxSamples {
            samples.removeFirst(samples.count - maxSamples)
        }
    }

    public mutating func clear() {
        samples.removeAll()
    }

    /// Estimates %/hour drain over the latest trailing contiguous non-charging run spanning >= 5 minutes.
    public var estimatedDrainPerHour: Double? {
        var run: [BatterySample] = []
        for sample in samples.reversed() {
            if sample.isCharging {
                break
            }
            run.append(sample)
        }
        guard run.count >= 2,
              let newest = run.first,
              let oldest = run.last else {
            return nil
        }
        let elapsed = newest.timestamp.timeIntervalSince(oldest.timestamp)
        guard elapsed >= Self.minimumDrainEstimateSpanSeconds else {
            return nil
        }
        let drop = oldest.percent - newest.percent
        guard drop > 0 else {
            return nil
        }
        return Double(drop) / (elapsed / 3600.0)
    }
}
