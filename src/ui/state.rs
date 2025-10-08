// SPDX-License-Identifier: GPL-3.0-only

//! Panel state management for the UI

use crate::core::config::AppConfig;
use crate::core::opencode::UsageMetrics;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents the current state of the panel display
#[derive(Debug, Clone)]
pub enum PanelState {
    /// Initial state when loading data
    Loading,
    /// Loading new data while displaying previous data
    LoadingWithData(UsageMetrics),
    /// Data successfully loaded and fresh
    Success(UsageMetrics),
    /// Data loaded but potentially outdated
    Stale(UsageMetrics),
    /// Error occurred during data loading
    Error(String),
}

impl PanelState {
    /// Returns true if the state is Loading or `LoadingWithData`
    #[must_use]
    pub fn is_loading(&self) -> bool {
        matches!(self, PanelState::Loading | PanelState::LoadingWithData(_))
    }

    /// Returns true if the state is Error
    #[must_use]
    pub fn is_error(&self) -> bool {
        matches!(self, PanelState::Error(_))
    }

    /// Returns true if the state has data (Success or Stale or `LoadingWithData`)
    #[must_use]
    pub fn has_data(&self) -> bool {
        matches!(
            self,
            PanelState::Success(_) | PanelState::Stale(_) | PanelState::LoadingWithData(_)
        )
    }

    /// Returns a reference to the usage data if available (Success, Stale, or `LoadingWithData`)
    #[must_use]
    pub fn get_usage(&self) -> Option<&UsageMetrics> {
        match self {
            PanelState::Success(usage)
            | PanelState::Stale(usage)
            | PanelState::LoadingWithData(usage) => Some(usage),
            _ => None,
        }
    }
}

/// Display mode for usage metrics
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    /// Show all-time usage data
    AllTime,
    /// Show today's usage data only
    Today,
    /// Show this month's usage data only
    Month,
    /// Show last month's usage data only
    LastMonth,
}

/// Cache time-to-live in seconds (60 seconds for quick mode switching)
const CACHE_TTL_SECONDS: i64 = 60;

/// Application state holding panel state and metadata
#[derive(Debug, Clone)]
pub struct AppState {
    /// Current panel state
    pub panel_state: PanelState,
    /// Timestamp of last successful data update
    pub last_update: Option<DateTime<Utc>>,
    /// Application configuration
    pub config: AppConfig,
    /// Current display mode (Today or `AllTime`)
    pub display_mode: DisplayMode,
    /// Today's usage for panel display (cached)
    pub today_usage: Option<UsageMetrics>,
    /// This month's usage for panel display (cached)
    pub month_usage: Option<UsageMetrics>,
    /// Last month's usage for panel display (cached)
    pub last_month_usage: Option<UsageMetrics>,
    /// All-time usage for panel display (cached)
    pub alltime_usage: Option<UsageMetrics>,
    /// Timestamp when today's usage was cached
    pub today_usage_cached_at: Option<DateTime<Utc>>,
    /// Timestamp when this month's usage was cached
    pub month_usage_cached_at: Option<DateTime<Utc>>,
    /// Timestamp when last month's usage was cached
    pub last_month_usage_cached_at: Option<DateTime<Utc>>,
    /// Timestamp when all-time usage was cached
    pub alltime_usage_cached_at: Option<DateTime<Utc>>,
}

impl AppState {
    /// Creates a new `AppState` with Loading state
    #[must_use]
    pub fn new(config: AppConfig) -> Self {
        let display_mode = config.display_mode;
        AppState {
            panel_state: PanelState::Loading,
            last_update: None,
            config,
            display_mode,
            today_usage: None,
            month_usage: None,
            last_month_usage: None,
            alltime_usage: None,
            today_usage_cached_at: None,
            month_usage_cached_at: None,
            last_month_usage_cached_at: None,
            alltime_usage_cached_at: None,
        }
    }

    /// Sets state to loading, preserving existing data if available
    pub fn set_loading(&mut self) {
        // If we have existing data, preserve it during loading
        if let Some(usage) = self.panel_state.get_usage() {
            self.panel_state = PanelState::LoadingWithData(usage.clone());
        } else {
            self.panel_state = PanelState::Loading;
        }
    }

    /// Updates state with successful data fetch
    pub fn update_success(&mut self, usage: UsageMetrics) {
        self.panel_state = PanelState::Success(usage);
        self.last_update = Some(Utc::now());
    }

    /// Updates state with error
    pub fn update_error(&mut self, error: String) {
        self.panel_state = PanelState::Error(error);
        // Don't update last_update timestamp on error
    }

    /// Marks current data as stale
    pub fn mark_stale(&mut self) {
        if let Some(usage) = self.panel_state.get_usage() {
            self.panel_state = PanelState::Stale(usage.clone());
        }
    }

    /// Checks if data should be refreshed based on last update time and config interval
    #[must_use]
    pub fn needs_refresh(&self) -> bool {
        match self.last_update {
            None => true,
            Some(last) => {
                let elapsed = Utc::now() - last;
                elapsed > chrono::Duration::seconds(i64::from(self.config.refresh_interval_seconds))
            }
        }
    }

    /// Checks if the application configuration is valid
    #[must_use]
    pub fn is_initialized(&self) -> bool {
        self.config.validate().is_ok()
    }

    /// Update today's usage for panel display
    pub fn update_today_usage(&mut self, usage: UsageMetrics) {
        self.today_usage = Some(usage);
        self.today_usage_cached_at = Some(Utc::now());
    }

    /// Clear today's usage cache
    pub fn clear_today_usage(&mut self) {
        self.today_usage = None;
        self.today_usage_cached_at = None;
    }

    /// Update this month's usage for panel display
    pub fn update_month_usage(&mut self, usage: UsageMetrics) {
        self.month_usage = Some(usage);
        self.month_usage_cached_at = Some(Utc::now());
    }

    /// Clear this month's usage cache
    pub fn clear_month_usage(&mut self) {
        self.month_usage = None;
        self.month_usage_cached_at = None;
    }

    /// Update last month's usage for panel display
    pub fn update_last_month_usage(&mut self, usage: UsageMetrics) {
        self.last_month_usage = Some(usage);
        self.last_month_usage_cached_at = Some(Utc::now());
    }

    /// Clear last month's usage cache
    pub fn clear_last_month_usage(&mut self) {
        self.last_month_usage = None;
        self.last_month_usage_cached_at = None;
    }

    /// Update all-time usage for panel display
    pub fn update_alltime_usage(&mut self, usage: UsageMetrics) {
        self.alltime_usage = Some(usage);
        self.alltime_usage_cached_at = Some(Utc::now());
    }

    /// Clear all-time usage cache
    pub fn clear_alltime_usage(&mut self) {
        self.alltime_usage = None;
        self.alltime_usage_cached_at = None;
    }

    /// Checks if the cache for the given display mode is valid (not stale)
    /// Returns true if cached data is fresh (within `CACHE_TTL_SECONDS`)
    #[must_use]
    pub fn is_cache_valid(&self, mode: DisplayMode) -> bool {
        let cache_timestamp = match mode {
            DisplayMode::Today => self.today_usage_cached_at,
            DisplayMode::Month => self.month_usage_cached_at,
            DisplayMode::LastMonth => self.last_month_usage_cached_at,
            DisplayMode::AllTime => self.alltime_usage_cached_at,
        };

        match cache_timestamp {
            None => false, // No cache means invalid
            Some(cached_at) => {
                let elapsed = Utc::now() - cached_at;
                elapsed <= chrono::Duration::seconds(CACHE_TTL_SECONDS)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::PanelMetric;
    use std::time::SystemTime;

    fn create_mock_usage_metrics() -> UsageMetrics {
        UsageMetrics {
            total_input_tokens: 1000,
            total_output_tokens: 500,
            total_reasoning_tokens: 200,
            total_cache_write_tokens: 100,
            total_cache_read_tokens: 50,
            total_cost: 0.15,
            interaction_count: 5,
            timestamp: SystemTime::now(),
        }
    }

    fn create_mock_config() -> AppConfig {
        AppConfig {
            storage_path: None, // Use default OpenCode storage path
            refresh_interval_seconds: 60,
            panel_metrics: vec![PanelMetric::Cost],
            use_raw_token_display: false,
            display_mode: DisplayMode::Today,
        }
    }

    // AppState tests
    #[test]
    fn test_app_state_initial_state() {
        let config = create_mock_config();
        let state = AppState::new(config.clone());

        assert!(state.panel_state.is_loading());
        assert_eq!(state.last_update, None);
        assert_eq!(state.config, config);
    }

    #[test]
    fn test_app_state_set_loading() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        // Start in Success state
        state.update_success(usage);
        assert!(matches!(state.panel_state, PanelState::Success(_)));

        // Set to loading
        state.set_loading();
        assert!(state.panel_state.is_loading());
    }

    #[test]
    fn test_app_state_update_to_success() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        state.update_success(usage.clone());

        assert!(matches!(state.panel_state, PanelState::Success(_)));
        assert_eq!(state.panel_state.get_usage(), Some(&usage));
        assert!(state.last_update.is_some());
    }

    #[test]
    fn test_app_state_update_to_error() {
        let config = create_mock_config();
        let mut state = AppState::new(config);

        state.update_error("API failed".to_string());

        assert!(state.panel_state.is_error());
        match &state.panel_state {
            PanelState::Error(msg) => assert_eq!(msg, "API failed"),
            _ => panic!("Expected Error state"),
        }
        // last_update should remain None (no successful update yet)
        assert_eq!(state.last_update, None);
    }

    #[test]
    fn test_app_state_mark_stale() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        // First update to success
        state.update_success(usage.clone());
        assert!(matches!(state.panel_state, PanelState::Success(_)));

        // Then mark as stale
        state.mark_stale();
        assert!(matches!(state.panel_state, PanelState::Stale(_)));
        assert_eq!(state.panel_state.get_usage(), Some(&usage));
    }

    #[test]
    fn test_needs_refresh_no_update() {
        let config = create_mock_config();
        let state = AppState::new(config);

        // No last_update means needs refresh
        assert!(state.needs_refresh());
    }

    #[test]
    fn test_needs_refresh_recent_update() {
        let config = create_mock_config(); // 900 seconds (15 min) interval
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        state.update_success(usage);

        // Just updated, should not need refresh
        assert!(!state.needs_refresh());
    }

    #[test]
    fn test_needs_refresh_stale_data() {
        let config = create_mock_config();
        let mut state = AppState::new(config);

        // Manually set old timestamp (16 minutes ago, beyond 15 min interval)
        state.last_update = Some(Utc::now() - chrono::Duration::seconds(960));

        assert!(state.needs_refresh());
    }

    #[test]
    fn test_is_initialized_valid_config() {
        let config = create_mock_config();
        let state = AppState::new(config);

        assert!(state.is_initialized());
    }

    #[test]
    fn test_is_initialized_invalid_config() {
        let invalid_config = AppConfig {
            storage_path: None,
            refresh_interval_seconds: 0, // Invalid: below minimum of 1
            panel_metrics: vec![PanelMetric::Cost],
            use_raw_token_display: false,
            display_mode: DisplayMode::Today,
        };
        let state = AppState::new(invalid_config);

        assert!(!state.is_initialized());
    }

    #[test]
    fn test_display_mode_default() {
        let config = create_mock_config();
        let state = AppState::new(config);
        assert_eq!(state.display_mode, DisplayMode::Today);
    }

    #[test]
    fn test_display_mode_initialized_from_config() {
        // Test that AppState::new reads display_mode from config
        let mut config = create_mock_config();
        config.display_mode = DisplayMode::Month;

        let state = AppState::new(config);
        assert_eq!(state.display_mode, DisplayMode::Month);

        // Test with AllTime
        let mut config2 = create_mock_config();
        config2.display_mode = DisplayMode::AllTime;

        let state2 = AppState::new(config2);
        assert_eq!(state2.display_mode, DisplayMode::AllTime);
    }

    #[test]
    fn test_display_mode_month_variant_exists() {
        let mode = DisplayMode::Month;
        assert_eq!(mode, DisplayMode::Month);
        assert_ne!(mode, DisplayMode::Today);
        assert_ne!(mode, DisplayMode::AllTime);
    }

    #[test]
    fn test_update_today_usage() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        assert!(state.today_usage.is_none());

        state.update_today_usage(usage.clone());
        assert!(state.today_usage.is_some());
        assert_eq!(state.today_usage.unwrap(), usage);
    }

    #[test]
    fn test_clear_today_usage() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        state.update_today_usage(usage);
        assert!(state.today_usage.is_some());

        state.clear_today_usage();
        assert!(state.today_usage.is_none());
    }

    #[test]
    fn test_update_month_usage() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        assert!(state.month_usage.is_none());

        state.update_month_usage(usage.clone());
        assert!(state.month_usage.is_some());
        assert_eq!(state.month_usage.unwrap(), usage);
    }

    #[test]
    fn test_clear_month_usage() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        state.update_month_usage(usage);
        assert!(state.month_usage.is_some());

        state.clear_month_usage();
        assert!(state.month_usage.is_none());
    }

    // DisplayMode serialization tests (TDD - RED PHASE)
    #[test]
    fn test_display_mode_can_be_serialized() {
        use serde_json;

        let mode = DisplayMode::Today;
        let json = serde_json::to_string(&mode).expect("should serialize DisplayMode::Today");
        assert!(!json.is_empty());

        let mode = DisplayMode::Month;
        let json = serde_json::to_string(&mode).expect("should serialize DisplayMode::Month");
        assert!(!json.is_empty());

        let mode = DisplayMode::AllTime;
        let json = serde_json::to_string(&mode).expect("should serialize DisplayMode::AllTime");
        assert!(!json.is_empty());
    }

    #[test]
    fn test_display_mode_can_be_deserialized() {
        use serde_json;

        let json = serde_json::to_string(&DisplayMode::Today).unwrap();
        let mode: DisplayMode =
            serde_json::from_str(&json).expect("should deserialize to DisplayMode::Today");
        assert_eq!(mode, DisplayMode::Today);

        let json = serde_json::to_string(&DisplayMode::Month).unwrap();
        let mode: DisplayMode =
            serde_json::from_str(&json).expect("should deserialize to DisplayMode::Month");
        assert_eq!(mode, DisplayMode::Month);

        let json = serde_json::to_string(&DisplayMode::AllTime).unwrap();
        let mode: DisplayMode =
            serde_json::from_str(&json).expect("should deserialize to DisplayMode::AllTime");
        assert_eq!(mode, DisplayMode::AllTime);
    }

    // Cache timestamp tests (TDD - RED PHASE)
    #[test]
    fn test_app_state_has_cache_timestamp_fields() {
        let config = create_mock_config();
        let state = AppState::new(config);

        // Verify cache timestamp fields exist and are initially None
        assert!(state.today_usage_cached_at.is_none());
        assert!(state.month_usage_cached_at.is_none());
        assert!(state.last_month_usage_cached_at.is_none());
    }

    #[test]
    fn test_update_today_usage_sets_timestamp() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        let before = Utc::now();
        state.update_today_usage(usage);
        let after = Utc::now();

        // Timestamp should be set and within the test time range
        assert!(state.today_usage_cached_at.is_some());
        let timestamp = state.today_usage_cached_at.unwrap();
        assert!(timestamp >= before && timestamp <= after);
    }

    #[test]
    fn test_update_month_usage_sets_timestamp() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        let before = Utc::now();
        state.update_month_usage(usage);
        let after = Utc::now();

        assert!(state.month_usage_cached_at.is_some());
        let timestamp = state.month_usage_cached_at.unwrap();
        assert!(timestamp >= before && timestamp <= after);
    }

    #[test]
    fn test_update_last_month_usage_sets_timestamp() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        let before = Utc::now();
        state.update_last_month_usage(usage);
        let after = Utc::now();

        assert!(state.last_month_usage_cached_at.is_some());
        let timestamp = state.last_month_usage_cached_at.unwrap();
        assert!(timestamp >= before && timestamp <= after);
    }

    #[test]
    fn test_clear_today_usage_clears_timestamp() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        state.update_today_usage(usage);
        assert!(state.today_usage_cached_at.is_some());

        state.clear_today_usage();
        assert!(state.today_usage_cached_at.is_none());
    }

    #[test]
    fn test_clear_month_usage_clears_timestamp() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        state.update_month_usage(usage);
        assert!(state.month_usage_cached_at.is_some());

        state.clear_month_usage();
        assert!(state.month_usage_cached_at.is_none());
    }

    #[test]
    fn test_clear_last_month_usage_clears_timestamp() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        state.update_last_month_usage(usage);
        assert!(state.last_month_usage_cached_at.is_some());

        state.clear_last_month_usage();
        assert!(state.last_month_usage_cached_at.is_none());
    }

    // Cache validation tests (TDD - RED PHASE)
    #[test]
    fn test_is_cache_valid_returns_false_when_cache_is_none() {
        let config = create_mock_config();
        let state = AppState::new(config);

        // No cache timestamp means cache is invalid
        assert!(!state.is_cache_valid(DisplayMode::Today));
        assert!(!state.is_cache_valid(DisplayMode::Month));
        assert!(!state.is_cache_valid(DisplayMode::LastMonth));
    }

    #[test]
    fn test_is_cache_valid_returns_true_when_cache_is_fresh() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        // Set fresh cache (just now)
        state.update_today_usage(usage.clone());
        state.update_month_usage(usage.clone());
        state.update_last_month_usage(usage);

        // Cache should be valid
        assert!(state.is_cache_valid(DisplayMode::Today));
        assert!(state.is_cache_valid(DisplayMode::Month));
        assert!(state.is_cache_valid(DisplayMode::LastMonth));
    }

    #[test]
    fn test_is_cache_valid_returns_false_when_cache_is_stale() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        // Set cache with old timestamp (61 seconds ago, beyond CACHE_TTL_SECONDS)
        state.update_today_usage(usage.clone());
        state.today_usage_cached_at = Some(Utc::now() - chrono::Duration::seconds(61));

        state.update_month_usage(usage.clone());
        state.month_usage_cached_at = Some(Utc::now() - chrono::Duration::seconds(61));

        state.update_last_month_usage(usage);
        state.last_month_usage_cached_at = Some(Utc::now() - chrono::Duration::seconds(61));

        // Cache should be invalid (stale)
        assert!(!state.is_cache_valid(DisplayMode::Today));
        assert!(!state.is_cache_valid(DisplayMode::Month));
        assert!(!state.is_cache_valid(DisplayMode::LastMonth));
    }

    #[test]
    fn test_is_cache_valid_returns_true_at_ttl_boundary() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        // Set cache exactly at TTL boundary (59 seconds ago, just within CACHE_TTL_SECONDS)
        state.update_today_usage(usage);
        state.today_usage_cached_at = Some(Utc::now() - chrono::Duration::seconds(59));

        // Cache should still be valid
        assert!(state.is_cache_valid(DisplayMode::Today));
    }

    #[test]
    fn test_is_cache_valid_returns_false_for_all_time_mode_when_no_cache() {
        let config = create_mock_config();
        let state = AppState::new(config);

        // AllTime mode should return false when there's no cached data
        assert!(!state.is_cache_valid(DisplayMode::AllTime));
    }

    #[test]
    fn test_is_cache_valid_returns_true_for_all_time_mode_when_cache_is_fresh() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        // Set fresh cache for AllTime
        state.update_alltime_usage(usage);

        // Cache should be valid
        assert!(state.is_cache_valid(DisplayMode::AllTime));
    }

    #[test]
    fn test_is_cache_valid_returns_false_for_all_time_mode_when_cache_is_stale() {
        let config = create_mock_config();
        let mut state = AppState::new(config);
        let usage = create_mock_usage_metrics();

        // Set stale cache for AllTime (61 seconds ago)
        state.update_alltime_usage(usage);
        state.alltime_usage_cached_at = Some(Utc::now() - chrono::Duration::seconds(61));

        // Cache should be invalid
        assert!(!state.is_cache_valid(DisplayMode::AllTime));
    }

    // PanelState tests
    #[test]
    fn test_panel_state_variants_exist() {
        let _ = PanelState::Loading;
        let _ = PanelState::Error("test error".to_string());
        let usage = create_mock_usage_metrics();
        let _ = PanelState::Success(usage.clone());
        let _ = PanelState::Stale(usage);
    }

    #[test]
    fn test_panel_state_error_message() {
        let error = PanelState::Error("API failed".to_string());
        match error {
            PanelState::Error(msg) => assert_eq!(msg, "API failed"),
            _ => panic!("Expected Error variant"),
        }
    }

    #[test]
    fn test_panel_state_success_holds_data() {
        let usage = create_mock_usage_metrics();
        let success = PanelState::Success(usage.clone());
        match success {
            PanelState::Success(data) => assert_eq!(data, usage),
            _ => panic!("Expected Success variant"),
        }
    }

    #[test]
    fn test_is_loading_returns_true_for_loading_state() {
        let state = PanelState::Loading;
        assert!(state.is_loading());

        let state = PanelState::Error("test".to_string());
        assert!(!state.is_loading());
    }

    #[test]
    fn test_is_error_returns_true_for_error_state() {
        let state = PanelState::Error("test".to_string());
        assert!(state.is_error());

        let state = PanelState::Loading;
        assert!(!state.is_error());
    }

    #[test]
    fn test_has_data_returns_true_for_success_and_stale() {
        let usage = create_mock_usage_metrics();

        let success = PanelState::Success(usage.clone());
        assert!(success.has_data());

        let stale = PanelState::Stale(usage);
        assert!(stale.has_data());

        let loading = PanelState::Loading;
        assert!(!loading.has_data());

        let error = PanelState::Error("test".to_string());
        assert!(!error.has_data());
    }

    #[test]
    fn test_get_usage_returns_data_for_success_and_stale() {
        let usage = create_mock_usage_metrics();

        let success = PanelState::Success(usage.clone());
        assert_eq!(success.get_usage(), Some(&usage));

        let stale = PanelState::Stale(usage.clone());
        assert_eq!(stale.get_usage(), Some(&usage));

        let loading = PanelState::Loading;
        assert_eq!(loading.get_usage(), None);

        let error = PanelState::Error("test".to_string());
        assert_eq!(error.get_usage(), None);
    }
}
