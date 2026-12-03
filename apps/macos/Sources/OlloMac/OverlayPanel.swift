import AppKit

/// Physical notch metrics inspected from the active `NSScreen`.
public struct MacNotchMetrics: Sendable {
    public let hasHardwareNotch: Bool
    public let notchWidthDp: Double
    public let menuBarHeightDp: Double

    public static func detect(for screen: NSScreen? = NSScreen.main) -> MacNotchMetrics {
        guard let screen else {
            return MacNotchMetrics(hasHardwareNotch: false, notchWidthDp: 0.0, menuBarHeightDp: 24.0)
        }
        let topInset = Double(screen.safeAreaInsets.top)
        let hasNotch = topInset > 0.0
        var notchWidth = 0.0
        if hasNotch,
           let leftRect = screen.auxiliaryTopLeftArea,
           let rightRect = screen.auxiliaryTopRightArea
        {
            notchWidth = max(0.0, Double(rightRect.minX - leftRect.maxX))
        }
        return MacNotchMetrics(
            hasHardwareNotch: hasNotch,
            notchWidthDp: notchWidth,
            menuBarHeightDp: max(24.0, topInset)
        )
    }
}

/// Non-activating floating `NSPanel` for Ollo on macOS 13+.
/// Guarantees zero foreground focus stealing and multi-space visibility.
public final class OverlayPanel: NSPanel {
    public init(contentRect: NSRect) {
        super.init(
            contentRect: contentRect,
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        isFloatingPanel = true
        level = .statusBar
        isOpaque = false
        backgroundColor = .clear
        hasShadow = false
        hidesOnDeactivate = false
        becomesKeyOnlyIfNeeded = true
        collectionBehavior = [
            .canJoinAllSpaces,
            .fullScreenAuxiliary,
            .ignoresCycle,
        ]
    }

    public override var canBecomeKey: Bool { false }
    public override var canBecomeMain: Bool { false }

    public func updatePillFrame(widthDp: Double, heightDp: Double, on screen: NSScreen? = NSScreen.main) {
        guard let targetScreen = screen ?? NSScreen.main else { return }
        let frame = targetScreen.frame
        let metrics = MacNotchMetrics.detect(for: targetScreen)
        let topMargin = metrics.hasHardwareNotch ? 0.0 : OlloDesignTokens.Geometry.topMarginFloatingDp
        let x = frame.midX - (widthDp * 0.5)
        let y = frame.maxY - heightDp - topMargin
        setFrame(NSRect(x: x, y: y, width: widthDp, height: heightDp), display: true)
    }
}
