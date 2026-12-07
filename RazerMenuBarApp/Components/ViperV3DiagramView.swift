import RazerCore
import SwiftUI

struct ViperV3DiagramView: View {
    let profile: MouseProfile
    @Binding var selectedControl: PhysicalControl

    private var accentColor: Color {
        profile.resolvedAccentColor.color
    }

    private var hasPrimaryClickWarning: Bool {
        !ProfileMappingValidator.warnings(for: profile).isEmpty
    }

    var body: some View {
        VStack(spacing: 12) {
            ZStack {
                ViperV3MouseBodyView(accentColor: accentColor)
                    .frame(width: 220, height: 340)

                hotspotButton(for: .leftClick, shortTitle: "Left", xOffset: -52, yOffset: -94)
                hotspotButton(for: .rightClick, shortTitle: "Right", xOffset: 52, yOffset: -94)
                hotspotButton(for: .wheelUp, shortTitle: "Scroll ↑", xOffset: 0, yOffset: -136)
                hotspotButton(for: .wheelClick, shortTitle: "Wheel", xOffset: 0, yOffset: -90)
                hotspotButton(for: .wheelDown, shortTitle: "Scroll ↓", xOffset: 0, yOffset: -46)
                hotspotButton(for: .dpiButton, shortTitle: "DPI / Top", xOffset: 0, yOffset: -2)
                hotspotButton(for: .sideButton2, shortTitle: "Side Front", xOffset: -92, yOffset: -18)
                hotspotButton(for: .sideButton1, shortTitle: "Side Back", xOffset: -92, yOffset: 30)
            }
            .frame(width: 290, height: 356)

            HStack(spacing: 14) {
                legendItem(color: accentColor, title: "Selected")
                legendItem(color: accentColor.opacity(0.65), filledDot: true, title: "Custom remap")
                if hasPrimaryClickWarning {
                    legendItem(color: .orange, filledDot: true, title: "Primary click missing")
                }
            }
            .font(.caption2)
            .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity)
    }

    private func legendItem(color: Color, filledDot: Bool = false, title: String) -> some View {
        HStack(spacing: 5) {
            if filledDot {
                Circle()
                    .fill(color)
                    .frame(width: 7, height: 7)
            } else {
                RoundedRectangle(cornerRadius: 2.5, style: .continuous)
                    .strokeBorder(color, lineWidth: 1.5)
                    .frame(width: 9, height: 9)
            }
            Text(title)
        }
    }

    @ViewBuilder
    private func hotspotButton(
        for control: PhysicalControl,
        shortTitle: String,
        xOffset: CGFloat,
        yOffset: CGFloat
    ) -> some View {
        let action = InputRemapperEngine.resolvedButtonAction(for: control, in: profile.buttonMappings)
        let isSelected = selectedControl == control
        let isRemapped = action != .passthrough
        let isPrimaryWarning = isPrimaryUnsafe(control: control, action: action)

        Button {
            selectedControl = control
        } label: {
            VStack(spacing: 2) {
                HStack(spacing: 4) {
                    if isPrimaryWarning {
                        Image(systemName: "exclamationmark.triangle.fill")
                            .font(.system(size: 8))
                            .foregroundStyle(.orange)
                    } else if isRemapped {
                        Circle()
                            .fill(accentColor)
                            .frame(width: 5, height: 5)
                    }
                    Text(shortTitle)
                        .font(.system(size: 10, weight: .semibold))
                        .lineLimit(1)
                }
                Text(compactActionLabel(action))
                    .font(.system(size: 9))
                    .foregroundStyle(isRemapped ? .primary : .secondary)
                    .lineLimit(1)
            }
            .padding(.horizontal, 7)
            .padding(.vertical, 4)
            .frame(minWidth: 68, maxWidth: 84)
            .background(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(hotspotFill(isSelected: isSelected, isPrimaryWarning: isPrimaryWarning))
            )
            .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(
                        hotspotBorder(isSelected: isSelected, isRemapped: isRemapped, isPrimaryWarning: isPrimaryWarning),
                        lineWidth: isSelected ? 2 : 1
                    )
            )
            .shadow(color: isSelected ? accentColor.opacity(0.28) : .clear, radius: 5, y: 1)
        }
        .buttonStyle(.plain)
        .offset(x: xOffset, y: yOffset)
        .accessibilityLabel(control.displayName)
        .accessibilityValue(action.displayName)
    }

    private func hotspotFill(isSelected: Bool, isPrimaryWarning: Bool) -> Color {
        if isSelected {
            return Color(nsColor: .windowBackgroundColor)
        }
        if isPrimaryWarning {
            return Color.orange.opacity(0.18)
        }
        return Color(nsColor: .controlBackgroundColor).opacity(0.92)
    }

    private func hotspotBorder(isSelected: Bool, isRemapped: Bool, isPrimaryWarning: Bool) -> Color {
        if isSelected {
            return accentColor
        }
        if isPrimaryWarning {
            return .orange
        }
        if isRemapped {
            return accentColor.opacity(0.55)
        }
        return Color.primary.opacity(0.16)
    }

    private func isPrimaryUnsafe(control: PhysicalControl, action: ButtonAction) -> Bool {
        guard hasPrimaryClickWarning else { return false }
        guard control == .leftClick || control == .rightClick else { return false }
        if case .passthrough = action { return false }
        if case let .mouseButton(target) = action {
            return (control == .leftClick && target != .left) || (control == .rightClick && target != .right)
        }
        return true
    }

    private func compactActionLabel(_ action: ButtonAction) -> String {
        switch action {
        case .passthrough: return "Default"
        case .disabled: return "Disabled"
        case let .mouseButton(target): return target.displayName
        case let .keyboardShortcut(shortcut): return shortcut.displayName
        case .nextDPIStage: return "DPI +"
        case .previousDPIStage: return "DPI −"
        case .nextProfile: return "Profile +"
        case .previousProfile: return "Profile −"
        case let .openApp(path): return URL(fileURLWithPath: path).deletingPathExtension().lastPathComponent
        case let .openURL(urlString):
            return URL(string: urlString)?.host ?? "Open URL"
        }
    }
}

private struct ViperV3MouseBodyView: View {
    let accentColor: Color

    var body: some View {
        ZStack {
            ViperV3SilhouetteShape()
                .fill(
                    LinearGradient(
                        colors: [
                            Color.primary.opacity(0.11),
                            Color.primary.opacity(0.05),
                            Color.primary.opacity(0.09)
                        ],
                        startPoint: .top,
                        endPoint: .bottom
                    )
                )
            ViperV3SilhouetteShape()
                .strokeBorder(Color.primary.opacity(0.22), lineWidth: 1.5)

            // Center split seam for left / right main triggers
            Path { path in
                path.move(to: CGPoint(x: 110, y: 12))
                path.addLine(to: CGPoint(x: 110, y: 138))
                path.move(to: CGPoint(x: 36, y: 122))
                path.addQuadCurve(to: CGPoint(x: 184, y: 122), control: CGPoint(x: 110, y: 134))
            }
            .stroke(Color.primary.opacity(0.16), lineWidth: 1)

            // Scroll wheel housing
            RoundedRectangle(cornerRadius: 7, style: .continuous)
                .fill(Color.primary.opacity(0.14))
                .overlay(
                    RoundedRectangle(cornerRadius: 7, style: .continuous)
                        .strokeBorder(Color.primary.opacity(0.25), lineWidth: 1)
                )
                .frame(width: 22, height: 52)
                .position(x: 110, y: 78)

            // DPI / LED pinhole dot
            Circle()
                .fill(accentColor.opacity(0.85))
                .frame(width: 7, height: 7)
                .position(x: 110, y: 146)

            // Left-side thumb buttons silhouette
            VStack(spacing: 8) {
                RoundedRectangle(cornerRadius: 3, style: .continuous)
                    .fill(Color.primary.opacity(0.24))
                    .frame(width: 7, height: 34)
                RoundedRectangle(cornerRadius: 3, style: .continuous)
                    .fill(Color.primary.opacity(0.24))
                    .frame(width: 7, height: 34)
            }
            .position(x: 24, y: 170)

            // Subtle palm crest emblem ring
            Circle()
                .strokeBorder(accentColor.opacity(0.25), lineWidth: 1.2)
                .frame(width: 34, height: 34)
                .position(x: 110, y: 248)
        }
        .accessibilityHidden(true)
    }
}

private struct ViperV3SilhouetteShape: InsettableShape {
    var insetAmount: CGFloat = 0

    func inset(by amount: CGFloat) -> ViperV3SilhouetteShape {
        var copy = self
        copy.insetAmount += amount
        return copy
    }

    func path(in rect: CGRect) -> Path {
        let insetRect = rect.insetBy(dx: insetAmount, dy: insetAmount)
        let w = insetRect.width
        let h = insetRect.height
        let ox = insetRect.minX
        let oy = insetRect.minY

        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint {
            CGPoint(x: ox + x * w, y: oy + y * h)
        }

        var path = Path()
        // Symmetrical ergonomic Viper V3 silhouette
        path.move(to: p(0.50, 0.03))
        // Top-right trigger flare
        path.addCurve(to: p(0.84, 0.14), control1: p(0.67, 0.03), control2: p(0.80, 0.06))
        // Right waist curve
        path.addCurve(to: p(0.79, 0.44), control1: p(0.88, 0.24), control2: p(0.82, 0.34))
        // Right rear palm flare
        path.addCurve(to: p(0.84, 0.72), control1: p(0.77, 0.54), control2: p(0.86, 0.61))
        // Bottom-right tail
        path.addCurve(to: p(0.50, 0.96), control1: p(0.82, 0.88), control2: p(0.68, 0.96))
        // Bottom-left tail
        path.addCurve(to: p(0.16, 0.72), control1: p(0.32, 0.96), control2: p(0.18, 0.88))
        // Left rear palm flare
        path.addCurve(to: p(0.21, 0.44), control1: p(0.14, 0.61), control2: p(0.23, 0.54))
        // Left waist curve
        path.addCurve(to: p(0.16, 0.14), control1: p(0.18, 0.34), control2: p(0.12, 0.24))
        // Top-left trigger flare
        path.addCurve(to: p(0.50, 0.03), control1: p(0.20, 0.06), control2: p(0.33, 0.03))
        path.closeSubpath()
        return path
    }
}
