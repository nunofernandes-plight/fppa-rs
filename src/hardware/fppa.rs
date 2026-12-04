//! FPPA-specific hardware abstractions.

use crate::error::{FppaError, FppaResult};
use std::time::Duration;

/// Configuration for host-side FPPA device management.
#[derive(Debug, Clone)]
pub struct FppaDeviceConfig {
    initialization_timeout: Duration,
    device_label: Option<String>,
}

impl FppaDeviceConfig {
    /// Creates a new configuration with the specified initialization timeout
    /// and optional device label.
    pub fn new(
        initialization_timeout: Duration,
        device_label: Option<String>,
    ) -> FppaResult<Self> {
        if initialization_timeout.is_zero() {
            return Err(FppaError::InvalidInput(
                "Initialization timeout must be greater than zero".to_string(),
            ));
        }

        Ok(Self {
            initialization_timeout,
            device_label,
        })
    }

    /// Returns the initialization timeout.
    pub fn initialization_timeout(&self) -> Duration {
        self.initialization_timeout
    }

    /// Returns the optional device label.
    pub fn device_label(&self) -> Option<&str> {
        self.device_label.as_deref()
    }
}

impl Default for FppaDeviceConfig {
    /// Creates a default configuration with a five-second timeout
    /// and no device label.
    fn default() -> Self {
        Self {
            initialization_timeout: Duration::from_secs(5),
            device_label: None,
        }
    }
}

/// Represents the operational lifecycle of an FPPA device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FppaDeviceState {
    /// The device has been created but not initialized.
    Uninitialized,

    /// Hardware initialization is in progress.
    Initializing,

    /// Hardware initialization has completed successfully.
    Ready,

    /// Device resources are being released.
    ShuttingDown,

    /// Device shutdown has completed.
    Shutdown,

    /// Initialization or resource management has failed.
    Failed,
}

/// Represents an FPPA hardware device.
#[derive(Debug)]
pub struct FppaDevice {
    config: FppaDeviceConfig,
    state: FppaDeviceState,
}

impl FppaDevice {
    /// Creates a new FPPA device using the default configuration.
    pub fn new() -> Self {
        Self::with_config(FppaDeviceConfig::default())
    }

    /// Creates a new FPPA device using the supplied configuration.
    pub fn with_config(config: FppaDeviceConfig) -> Self {
        Self {
            config,
            state: FppaDeviceState::Uninitialized,
        }
    }

    /// Returns a reference to the device configuration.
    pub fn config(&self) -> &FppaDeviceConfig {
        &self.config
    }

    /// Returns the current device state.
    pub fn state(&self) -> FppaDeviceState {
        self.state
    }

    /// Changes the device state after validating the transition.
    pub(crate) fn transition_to(
        &mut self,
        next_state: FppaDeviceState,
    ) -> FppaResult<()> {
        let valid_transition = matches!(
            (self.state, next_state),
            (
                FppaDeviceState::Uninitialized,
                FppaDeviceState::Initializing
            )
                | (
                    FppaDeviceState::Initializing,
                    FppaDeviceState::Ready
                )
                | (
                    FppaDeviceState::Initializing,
                    FppaDeviceState::Failed
                )
                | (
                    FppaDeviceState::Ready,
                    FppaDeviceState::ShuttingDown
                )
                | (
                    FppaDeviceState::Failed,
                    FppaDeviceState::ShuttingDown
                )
                | (
                    FppaDeviceState::ShuttingDown,
                    FppaDeviceState::Shutdown
                )
                | (
                    FppaDeviceState::ShuttingDown,
                    FppaDeviceState::Failed
                )
        );

        if !valid_transition {
            return Err(FppaError::InvalidState(format!(
                "Invalid FPPA device state transition: {:?} -> {:?}",
                self.state, next_state
            )));
        }

        self.state = next_state;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_new_accepts_valid_timeout_and_label() {
        let config = FppaDeviceConfig::new(
            Duration::from_secs(10),
            Some("FPPA device".to_string()),
        )
        .unwrap();

        assert_eq!(
            config.initialization_timeout(),
            Duration::from_secs(10)
        );
        assert_eq!(config.device_label(), Some("FPPA device"));
    }

    #[test]
    fn config_new_accepts_missing_label() {
        let config = FppaDeviceConfig::new(
            Duration::from_secs(10),
            None,
        )
        .unwrap();

        assert_eq!(config.device_label(), None);
    }

    #[test]
    fn config_new_rejects_zero_timeout() {
        let result = FppaDeviceConfig::new(
            Duration::ZERO,
            None,
        );

        assert!(matches!(
            result,
            Err(FppaError::InvalidInput(_))
        ));
    }

    #[test]
    fn default_config_has_five_second_timeout() {
        let config = FppaDeviceConfig::default();

        assert_eq!(
            config.initialization_timeout(),
            Duration::from_secs(5)
        );
        assert_eq!(config.device_label(), None);
    }

    #[test]
    fn device_new_uses_default_configuration() {
        let device = FppaDevice::new();

        assert_eq!(
            device.config().initialization_timeout(),
            Duration::from_secs(5)
        );
        assert_eq!(device.config().device_label(), None);
        assert_eq!(
            device.state(),
            FppaDeviceState::Uninitialized
        );
    }

    #[test]
    fn device_with_config_stores_supplied_configuration() {
        let config = FppaDeviceConfig::new(
            Duration::from_secs(10),
            Some("FPPA device".to_string()),
        )
        .unwrap();

        let device = FppaDevice::with_config(config);

        assert_eq!(
            device.config().initialization_timeout(),
            Duration::from_secs(10)
        );
        assert_eq!(
            device.config().device_label(),
            Some("FPPA device")
        );
        assert_eq!(
            device.state(),
            FppaDeviceState::Uninitialized
        );
    }

    #[test]
    fn device_allows_valid_initialization_and_shutdown_transitions() {
        let mut device = FppaDevice::new();

        device
            .transition_to(FppaDeviceState::Initializing)
            .unwrap();

        assert_eq!(
            device.state(),
            FppaDeviceState::Initializing
        );

        device
            .transition_to(FppaDeviceState::Ready)
            .unwrap();

        assert_eq!(
            device.state(),
            FppaDeviceState::Ready
        );

        device
            .transition_to(FppaDeviceState::ShuttingDown)
            .unwrap();

        assert_eq!(
            device.state(),
            FppaDeviceState::ShuttingDown
        );

        device
            .transition_to(FppaDeviceState::Shutdown)
            .unwrap();

        assert_eq!(
            device.state(),
            FppaDeviceState::Shutdown
        );
    }

    #[test]
    fn device_allows_failed_initialization_cleanup() {
        let mut device = FppaDevice::new();

        device
            .transition_to(FppaDeviceState::Initializing)
            .unwrap();

        device
            .transition_to(FppaDeviceState::Failed)
            .unwrap();

        assert_eq!(
            device.state(),
            FppaDeviceState::Failed
        );

        device
            .transition_to(FppaDeviceState::ShuttingDown)
            .unwrap();

        device
            .transition_to(FppaDeviceState::Shutdown)
            .unwrap();

        assert_eq!(
            device.state(),
            FppaDeviceState::Shutdown
        );
    }

    #[test]
    fn device_records_shutdown_failure() {
        let mut device = FppaDevice::new();

        device
            .transition_to(FppaDeviceState::Initializing)
            .unwrap();

        device
            .transition_to(FppaDeviceState::Ready)
            .unwrap();

        device
            .transition_to(FppaDeviceState::ShuttingDown)
            .unwrap();

        device
            .transition_to(FppaDeviceState::Failed)
            .unwrap();

        assert_eq!(
            device.state(),
            FppaDeviceState::Failed
        );
    }

    #[test]
    fn device_rejects_invalid_transitions_without_changing_state() {
        let mut device = FppaDevice::new();

        // Uninitialized -> Ready must be rejected.
        let result = device.transition_to(FppaDeviceState::Ready);

        assert!(matches!(
            result,
            Err(FppaError::InvalidState(_))
        ));

        assert_eq!(
            device.state(),
            FppaDeviceState::Uninitialized
        );

        // Failed -> Initializing must be rejected.
        device
            .transition_to(FppaDeviceState::Initializing)
            .unwrap();

        device
            .transition_to(FppaDeviceState::Failed)
            .unwrap();

        let result = device.transition_to(FppaDeviceState::Initializing);

        assert!(matches!(
            result,
            Err(FppaError::InvalidState(_))
        ));

        assert_eq!(
            device.state(),
            FppaDeviceState::Failed
        );

        // Shutdown -> Initializing must be rejected.
        let mut shutdown_device = FppaDevice::new();

        shutdown_device
            .transition_to(FppaDeviceState::Initializing)
            .unwrap();

        shutdown_device
            .transition_to(FppaDeviceState::Ready)
            .unwrap();

        shutdown_device
            .transition_to(FppaDeviceState::ShuttingDown)
            .unwrap();

        shutdown_device
            .transition_to(FppaDeviceState::Shutdown)
            .unwrap();

        let result =
            shutdown_device.transition_to(FppaDeviceState::Initializing);

        assert!(matches!(
            result,
            Err(FppaError::InvalidState(_))
        ));

        assert_eq!(
            shutdown_device.state(),
            FppaDeviceState::Shutdown
        );
    }
}

