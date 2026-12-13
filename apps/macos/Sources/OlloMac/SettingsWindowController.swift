import AppKit

/// Manages the Desktop Settings window using strict Destroy-on-Close semantics.
/// Window, view hierarchy, and GPU surface references are released when closed.
public final class SettingsWindowController: NSObject, NSWindowDelegate {
    private var window: NSWindow?
    private let onDidClose: () -> Void

    public init(onDidClose: @escaping () -> Void) {
        self.onDidClose = onDidClose
        super.init()
    }

    public func showOrFocus() {
        if let existing = window {
            existing.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
            return
        }

        let created = NSWindow(
            contentRect: NSRect(
                x: 0,
                y: 0,
                width: OlloDesignTokens.Geometry.settingsWidthDp,
                height: OlloDesignTokens.Geometry.settingsHeightDp
            ),
            styleMask: [.titled, .closable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        created.title = "Ollo Settings"
        created.isReleasedWhenClosed = false
        created.center()
        created.delegate = self

        let label = NSTextField(labelWithString: "Ollo Settings (Destroy-on-Close host ready for ollo-renderer GPU surface)")
        label.alignment = .center
        label.translatesAutoresizingMaskIntoConstraints = false
        if let contentView = created.contentView {
            contentView.addSubview(label)
            NSLayoutConstraint.activate([
                label.centerXAnchor.constraint(equalTo: contentView.centerXAnchor),
                label.centerYAnchor.constraint(equalTo: contentView.centerYAnchor),
            ])
        }

        created.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        self.window = created
    }

    public func windowWillClose(_ notification: Notification) {
        window?.delegate = nil
        window = nil
        onDidClose()
    }
}
