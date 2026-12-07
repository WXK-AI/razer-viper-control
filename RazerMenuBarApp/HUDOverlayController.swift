import AppKit
import RazerCore
import SwiftUI

@MainActor
final class HUDOverlayController {
    enum Payload {
        case dpi(stage: Int, stageCount: Int, dpiX: Int, dpiY: Int, stages: [Int])
        case profile(
            name: String,
            iconName: String,
            accent: ProfileAccentColor,
            dpiX: Int,
            pollingRateHz: Int,
            autoAppName: String?
        )
        case remapper(paused: Bool)
    }

    private var panel: NSPanel?
    private var effectView: NSVisualEffectView?
    private var hostingView: NSHostingView<HUDContentView>?
    private var hideWorkItem: DispatchWorkItem?
    private var animationGeneration: UInt64 = 0

    func show(_ payload: Payload) {
        hideWorkItem?.cancel()
        animationGeneration &+= 1
        let generation = animationGeneration

        let panel = ensurePanel()
        let contentView = HUDContentView(payload: payload)

        if let hostingView {
            hostingView.rootView = contentView
        } else {
            let newHosting = NSHostingView(rootView: contentView)
            newHosting.translatesAutoresizingMaskIntoConstraints = false
            if let effectView {
                effectView.addSubview(newHosting)
                NSLayoutConstraint.activate([
                    newHosting.leadingAnchor.constraint(equalTo: effectView.leadingAnchor),
                    newHosting.trailingAnchor.constraint(equalTo: effectView.trailingAnchor),
                    newHosting.topAnchor.constraint(equalTo: effectView.topAnchor),
                    newHosting.bottomAnchor.constraint(equalTo: effectView.bottomAnchor)
                ])
            }
            hostingView = newHosting
        }

        hostingView?.layoutSubtreeIfNeeded()
        let fittingSize = hostingView?.fittingSize ?? NSSize(width: 280, height: 84)
        let width = max(fittingSize.width, 236)
        let height = max(fittingSize.height, 64)
        let origin = hudOrigin(for: NSSize(width: width, height: height))

        panel.setFrame(NSRect(x: origin.x, y: origin.y, width: width, height: height), display: true)
        effectView?.frame = NSRect(x: 0, y: 0, width: width, height: height)

        let reduceMotion = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        if reduceMotion {
            panel.alphaValue = 1
            panel.orderFrontRegardless()
        } else {
            if !panel.isVisible {
                panel.alphaValue = 0
            }
            panel.orderFrontRegardless()
            NSAnimationContext.runAnimationGroup { context in
                context.duration = 0.14
                panel.animator().alphaValue = 1
            }
        }

        let workItem = DispatchWorkItem { [weak self] in
            Task { @MainActor in
                self?.dismiss(generation: generation)
            }
        }
        hideWorkItem = workItem
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.4, execute: workItem)
    }

    private func dismiss(generation: UInt64) {
        guard animationGeneration == generation, let panel else { return }
        if NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            panel.orderOut(nil)
            return
        }
        NSAnimationContext.runAnimationGroup({ context in
            context.duration = 0.20
            panel.animator().alphaValue = 0
        }, completionHandler: { [weak self, weak panel] in
            Task { @MainActor in
                guard let self, self.animationGeneration == generation else { return }
                panel?.orderOut(nil)
            }
        })
    }

    private func ensurePanel() -> NSPanel {
        if let panel {
            return panel
        }
        let created = NSPanel(
            contentRect: NSRect(x: 0, y: 0, width: 280, height: 84),
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        created.level = .statusBar
        created.isOpaque = false
        created.backgroundColor = .clear
        created.hasShadow = true
        created.ignoresMouseEvents = true
        created.hidesOnDeactivate = false
        created.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]

        let visual = NSVisualEffectView(frame: NSRect(x: 0, y: 0, width: 280, height: 84))
        visual.material = .hudWindow
        visual.blendingMode = .behindWindow
        visual.state = .active
        visual.wantsLayer = true
        visual.layer?.cornerRadius = 16
        visual.layer?.cornerCurve = .continuous
        visual.layer?.masksToBounds = true
        visual.layer?.borderWidth = 1
        visual.layer?.borderColor = NSColor.labelColor.withAlphaComponent(0.14).cgColor

        created.contentView = visual
        self.effectView = visual
        self.panel = created
        return created
    }

    private func hudOrigin(for size: NSSize) -> NSPoint {
        let mousePoint = NSEvent.mouseLocation
        let screen = NSScreen.screens.first(where: { NSMouseInRect(mousePoint, $0.frame, false) })
            ?? NSScreen.main
            ?? NSScreen.screens.first
        let visible = screen?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        let x = visible.origin.x + ((visible.width - size.width) / 2.0)
        let y = visible.origin.y + 84.0
        return NSPoint(x: round(x), y: round(y))
    }
}

private struct HUDContentView: View {
    let payload: HUDOverlayController.Payload

    var body: some View {
        Group {
            switch payload {
            case let .dpi(stage, stageCount, dpiX, dpiY, stages):
                dpiBody(stage: stage, stageCount: stageCount, dpiX: dpiX, dpiY: dpiY, stages: stages)
            case let .profile(name, iconName, accent, dpiX, pollingRateHz, autoAppName):
                profileBody(
                    name: name,
                    iconName: iconName,
                    accent: accent,
                    dpiX: dpiX,
                    pollingRateHz: pollingRateHz,
                    autoAppName: autoAppName
                )
            case let .remapper(paused):
                remapperBody(paused: paused)
            }
        }
        .padding(.horizontal, 18)
        .padding(.vertical, 12)
    }

    private func dpiBody(stage: Int, stageCount: Int, dpiX: Int, dpiY: Int, stages: [Int]) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 10) {
                Image(systemName: "scope")
                    .font(.title3.weight(.semibold))
                    .foregroundStyle(ProfileAccentColor.emerald.color)
                VStack(alignment: .leading, spacing: 1) {
                    Text(dpiX == dpiY ? "\(dpiX) DPI" : "\(dpiX) × \(dpiY) DPI")
                        .font(.title3.weight(.bold).monospacedDigit())
                    Text("Stage \(stage) of \(stageCount)")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }
            if !stages.isEmpty {
                HStack(spacing: 5) {
                    ForEach(Array(stages.enumerated()), id: \.offset) { idx, _ in
                        Capsule()
                            .fill(idx + 1 == stage ? ProfileAccentColor.emerald.color : Color.primary.opacity(0.18))
                            .frame(width: idx + 1 == stage ? 24 : 14, height: 5)
                    }
                }
            }
        }
    }

    private func profileBody(
        name: String,
        iconName: String,
        accent: ProfileAccentColor,
        dpiX: Int,
        pollingRateHz: Int,
        autoAppName: String?
    ) -> some View {
        HStack(spacing: 12) {
            Image(systemName: iconName)
                .font(.title2.weight(.semibold))
                .foregroundStyle(accent.color)
                .frame(width: 32, height: 32)
                .background(RoundedRectangle(cornerRadius: 8, style: .continuous).fill(accent.color.opacity(0.16)))

            VStack(alignment: .leading, spacing: 2) {
                Text(name)
                    .font(.headline)
                    .lineLimit(1)
                if let autoAppName, !autoAppName.isEmpty {
                    Text("Auto-switched for \(autoAppName) • \(dpiX) DPI • \(pollingRateHz) Hz")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                } else {
                    Text("\(dpiX) DPI • \(pollingRateHz) Hz")
                        .font(.caption.monospacedDigit())
                        .foregroundStyle(.secondary)
                }
            }
        }
    }

    private func remapperBody(paused: Bool) -> some View {
        let tint: Color = paused ? .orange : ProfileAccentColor.emerald.color
        return HStack(spacing: 12) {
            Image(systemName: paused ? "pause.circle.fill" : "play.circle.fill")
                .font(.title2)
                .foregroundStyle(tint)
            VStack(alignment: .leading, spacing: 2) {
                Text(paused ? "Remapper Paused" : "Remapper Resumed")
                    .font(.headline)
                Text(paused ? "Press ⌃⌥⌘R or resume from menu bar" : "Session button & wheel remaps active")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }
}
