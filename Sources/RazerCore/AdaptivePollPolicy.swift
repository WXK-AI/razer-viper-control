import Foundation

public enum AdaptivePollPolicy {
    public static let activeIntervalSeconds: TimeInterval = 5
    public static let idleIntervalSeconds: TimeInterval = 30

    /// Drops background polling to 30s once connected and hidden when event-driven removal monitoring is healthy.
    public static func interval(
        isConnected: Bool,
        isUIVisible: Bool,
        removalMonitoringStatus: DeviceRemovalMonitoringStatus,
        hasPendingAutoApply: Bool
    ) -> TimeInterval {
        guard isConnected,
              !isUIVisible,
              removalMonitoringStatus == .active,
              !hasPendingAutoApply else {
            return activeIntervalSeconds
        }
        return idleIntervalSeconds
    }

    public static func cadenceDescription(interval: TimeInterval) -> String {
        if interval >= idleIntervalSeconds {
            return "\(Int(idleIntervalSeconds))s (power-saving idle)"
        }
        return "\(Int(activeIntervalSeconds))s (active)"
    }
}
