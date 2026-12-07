import AppKit
import RazerCore
import SwiftUI

extension ProfileAccentColor {
    var color: Color {
        switch self {
        case .emerald:
            return Color(red: 0.16, green: 0.74, blue: 0.34)
        case .blue:
            return .blue
        case .indigo:
            return .indigo
        case .purple:
            return .purple
        case .pink:
            return .pink
        case .orange:
            return .orange
        case .amber:
            return Color(red: 0.88, green: 0.58, blue: 0.08)
        case .teal:
            return .teal
        case .graphite:
            return .secondary
        }
    }
}

struct SurfaceCard<Content: View>: View {
    var accentBorder: Color?
    var padding: CGFloat = 14
    @ViewBuilder var content: () -> Content

    init(
        accentBorder: Color? = nil,
        padding: CGFloat = 14,
        @ViewBuilder content: @escaping () -> Content
    ) {
        self.accentBorder = accentBorder
        self.padding = padding
        self.content = content
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            content()
        }
        .padding(padding)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .fill(Color(nsColor: .controlBackgroundColor).opacity(0.65))
        )
        .overlay(
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .strokeBorder(accentBorder ?? Color.primary.opacity(0.08), lineWidth: 1)
        )
    }
}

struct StatusPill: View {
    let title: String
    let color: Color
    var systemImage: String?

    var body: some View {
        HStack(spacing: 5) {
            if let systemImage {
                Image(systemName: systemImage)
                    .font(.caption2.weight(.semibold))
            } else {
                Circle()
                    .fill(color)
                    .frame(width: 7, height: 7)
            }
            Text(title)
                .font(.caption.weight(.medium))
                .lineLimit(1)
        }
        .foregroundStyle(color)
        .padding(.horizontal, 8)
        .padding(.vertical, 3.5)
        .background(Capsule().fill(color.opacity(0.12)))
        .overlay(Capsule().strokeBorder(color.opacity(0.22), lineWidth: 0.5))
    }
}

struct BatteryBarView: View {
    let percent: Int
    let isCharging: Bool
    let isLow: Bool
    var showPercentageText: Bool = true

    private var clampedPercent: Int {
        min(max(percent, 0), 100)
    }

    private var fillColor: Color {
        if isCharging {
            return ProfileAccentColor.emerald.color
        }
        if isLow || clampedPercent <= 15 {
            return .red
        }
        if clampedPercent <= 30 {
            return .orange
        }
        return ProfileAccentColor.emerald.color
    }

    var body: some View {
        HStack(spacing: 6) {
            GeometryReader { proxy in
                let width = max(0, proxy.size.width)
                let fillWidth = max(clampedPercent > 0 ? 4 : 0, width * CGFloat(clampedPercent) / 100.0)
                ZStack(alignment: .leading) {
                    Capsule()
                        .fill(Color.primary.opacity(0.10))
                    Capsule()
                        .fill(fillColor)
                        .frame(width: fillWidth)
                }
            }
            .frame(width: 46, height: 8)
            .accessibilityHidden(true)

            if isCharging {
                Image(systemName: "bolt.fill")
                    .font(.caption2.weight(.semibold))
                    .foregroundStyle(ProfileAccentColor.emerald.color)
            }

            if showPercentageText {
                Text("\(clampedPercent)%")
                    .font(.callout.weight(.semibold).monospacedDigit())
                    .foregroundStyle(isLow ? .orange : .primary)
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("Battery")
        .accessibilityValue(isCharging ? "\(clampedPercent) percent, charging" : "\(clampedPercent) percent")
    }
}

struct BatterySparklineView: View {
    let samples: [BatterySample]
    var accent: Color = ProfileAccentColor.emerald.color

    var body: some View {
        if samples.count < 2 {
            HStack(spacing: 6) {
                Image(systemName: "chart.xyaxis.line")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Text("Collecting battery history as the mouse stays connected…")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            .frame(maxWidth: .infinity, minHeight: 54, alignment: .leading)
        } else {
            VStack(alignment: .leading, spacing: 6) {
                Canvas { context, size in
                    let width = size.width
                    let height = size.height
                    guard width > 4, height > 4 else { return }

                    let count = samples.count
                    let stepX = width / CGFloat(max(count - 1, 1))
                    let points: [CGPoint] = samples.enumerated().map { idx, sample in
                        let x = CGFloat(idx) * stepX
                        let normalized = CGFloat(min(max(sample.percent, 0), 100)) / 100.0
                        let y = height - (normalized * (height - 8)) - 4
                        return CGPoint(x: x, y: y)
                    }

                    var linePath = Path()
                    for (index, pt) in points.enumerated() {
                        if index == 0 {
                            linePath.move(to: pt)
                        } else {
                            linePath.addLine(to: pt)
                        }
                    }

                    var areaPath = linePath
                    if let last = points.last, let first = points.first {
                        areaPath.addLine(to: CGPoint(x: last.x, y: height))
                        areaPath.addLine(to: CGPoint(x: first.x, y: height))
                        areaPath.closeSubpath()
                    }

                    context.fill(
                        areaPath,
                        with: .linearGradient(
                            Gradient(colors: [accent.opacity(0.28), accent.opacity(0.02)]),
                            startPoint: CGPoint(x: 0, y: 0),
                            endPoint: CGPoint(x: 0, y: height)
                        )
                    )
                    context.stroke(linePath, with: .color(accent), lineWidth: 2)

                    if let last = points.last {
                        let dotRect = CGRect(x: last.x - 3.5, y: last.y - 3.5, width: 7, height: 7)
                        context.fill(Path(ellipseIn: dotRect), with: .color(accent))
                    }
                }
                .frame(height: 64)
                .accessibilityLabel("Battery history sparkline")
                .accessibilityValue("\(samples.count) recorded samples")

                if let first = samples.first, let last = samples.last {
                    HStack {
                        Text("\(first.percent)% earliest")
                            .font(.caption2.monospacedDigit())
                            .foregroundStyle(.secondary)
                        Spacer()
                        Text("\(samples.count) samples • \(last.percent)% latest")
                            .font(.caption2.monospacedDigit())
                            .foregroundStyle(.secondary)
                    }
                }
            }
        }
    }
}

struct KeycapBadge: View {
    let text: String

    var body: some View {
        Text(text)
            .font(.system(.caption, design: .rounded).weight(.semibold))
            .padding(.horizontal, 7)
            .padding(.vertical, 3)
            .background(
                RoundedRectangle(cornerRadius: 6, style: .continuous)
                    .fill(Color(nsColor: .controlColor))
            )
            .overlay(
                RoundedRectangle(cornerRadius: 6, style: .continuous)
                    .strokeBorder(Color.primary.opacity(0.16), lineWidth: 0.75)
            )
    }
}

struct EmptyStateView: View {
    let systemImage: String
    let title: String
    let subtitle: String

    var body: some View {
        VStack(spacing: 8) {
            Image(systemName: systemImage)
                .font(.title2)
                .foregroundStyle(.secondary)
            Text(title)
                .font(.headline)
            Text(subtitle)
                .font(.caption)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 320)
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 20)
    }
}
