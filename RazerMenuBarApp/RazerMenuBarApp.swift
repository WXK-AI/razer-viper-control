import AppKit
import RazerCore
import SwiftUI

@main
struct RazerMenuBarApp: App {
    @StateObject private var model = AppModel()
    @Environment(\.openWindow) private var openWindow

    var body: some Scene {
        MenuBarExtra {
            MenuBarPopoverView(model: model, openControlCenter: {
                openControlCenterWindow()
            })
        } label: {
            StatusItemLabel(
                status: model.menuStatus,
                labelText: model.menuBarLabelText
            )
        }
        .menuBarExtraStyle(.window)

        Window("Razer Viper Control", id: "control-center") {
            ControlCenterView(model: model)
        }
        .defaultSize(width: 920, height: 660)
    }

    private func openControlCenterWindow() {
        openWindow(id: "control-center")
        // LSUIElement apps don't auto-activate, so bring the Control Center window to front explicitly.
        NSApp.activate(ignoringOtherApps: true)
        DispatchQueue.main.async {
            if let window = NSApp.windows.first(where: { $0.identifier?.rawValue == "control-center" }) {
                window.makeKeyAndOrderFront(nil)
                window.orderFrontRegardless()
            }
        }
    }
}

/// Thin status-item label driven by `MenuStatusPresentation` and `MenuBarDisplayMode`.
private struct StatusItemLabel: View {
    let status: MenuStatusPresentation
    let labelText: String?

    var body: some View {
        HStack(spacing: 4) {
            Image(systemName: status.isConnected ? "computermouse.fill" : "computermouse")
            if status.statusItemShowsCharging {
                Image(systemName: "bolt.fill")
                    .imageScale(.small)
            }
            if let labelText, !labelText.isEmpty {
                Text(labelText)
                    .monospacedDigit()
                    .foregroundStyle(status.statusItemIsLowBattery ? .orange : .primary)
            }
        }
    }
}
