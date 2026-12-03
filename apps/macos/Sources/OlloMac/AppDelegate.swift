import AppKit

public final class AppDelegate: NSObject, NSApplicationDelegate {
    private var overlayPanel: OverlayPanel?
    private var statusItem: NSStatusItem?
    private var settingsController: SettingsWindowController?

    public func applicationDidFinishLaunching(_ notification: Notification) {
        let initialWidth = OlloDesignTokens.Geometry.collapsedWidthDp
        let initialHeight = OlloDesignTokens.Geometry.collapsedHeightDp
        let panel = OverlayPanel(contentRect: NSRect(x: 0, y: 0, width: initialWidth, height: initialHeight))
        panel.updatePillFrame(widthDp: initialWidth, heightDp: initialHeight)
        panel.orderFrontRegardless()
        overlayPanel = panel

        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        item.button?.title = "O"
        let menu = NSMenu()
        menu.addItem(NSMenuItem(title: "Settings...", action: #selector(openSettings), keyEquivalent: ","))
        menu.addItem(NSMenuItem.separator())
        menu.addItem(NSMenuItem(title: "Quit Ollo", action: #selector(quitApp), keyEquivalent: "q"))
        item.menu = menu
        statusItem = item
    }

    @objc private func openSettings() {
        if settingsController == nil {
            settingsController = SettingsWindowController { [weak self] in
                self?.settingsController = nil
            }
        }
        settingsController?.showOrFocus()
    }

    @objc private func quitApp() {
        NSApp.terminate(nil)
    }
}
