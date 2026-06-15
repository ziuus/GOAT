#![allow(dead_code)]
use crate::config::BrowserConfig;
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BrowserProviderKind {
    None,
    ManualStub,
    Playwright,
    BrowserUse,
    ExternalCommand,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BrowserSessionStatus {
    Starting,
    Active,
    Idle,
    Closed,
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSession {
    pub id: String,
    pub provider: BrowserProviderKind,
    pub status: BrowserSessionStatus,
    pub started_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BrowserActionKind {
    OpenUrl(String),
    Reload,
    Back,
    Forward,
    Screenshot,
    ReadText,
    InspectDom,
    Click(String),
    TypeText(String, String),
    SubmitForm(String),
    Wait(u64),
    EvaluateReadonlyJs(String),
    DownloadFile(String),
    CloseSession,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BrowserRiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl BrowserActionKind {
    pub fn risk_level(&self, url: &str) -> BrowserRiskLevel {
        let is_local = url.starts_with("http://localhost") || url.starts_with("http://127.0.0.1");

        match self {
            BrowserActionKind::ReadText | BrowserActionKind::InspectDom => BrowserRiskLevel::Low,
            BrowserActionKind::Wait(_)
            | BrowserActionKind::Reload
            | BrowserActionKind::Back
            | BrowserActionKind::Forward => BrowserRiskLevel::Low,
            BrowserActionKind::CloseSession => BrowserRiskLevel::Low,
            BrowserActionKind::Screenshot => {
                if is_local {
                    BrowserRiskLevel::Low
                } else {
                    BrowserRiskLevel::Medium
                }
            }
            BrowserActionKind::OpenUrl(_) => {
                if is_local {
                    BrowserRiskLevel::Low
                } else {
                    BrowserRiskLevel::Medium
                }
            }
            BrowserActionKind::Click(_) => BrowserRiskLevel::Medium,
            BrowserActionKind::TypeText(_, _) => BrowserRiskLevel::High,
            BrowserActionKind::SubmitForm(_) => BrowserRiskLevel::High,
            BrowserActionKind::DownloadFile(_) => BrowserRiskLevel::High,
            BrowserActionKind::EvaluateReadonlyJs(_) => BrowserRiskLevel::High,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserAction {
    pub kind: BrowserActionKind,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserActionPlan {
    pub actions: Vec<BrowserAction>,
    pub goal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserObservation {
    pub text_content: Option<String>,
    pub dom_summary: Option<String>,
    pub console_errors: Vec<String>,
    pub current_url: String,
    pub page_title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserScreenshot {
    pub path: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserActionResult {
    pub success: bool,
    pub observation: Option<BrowserObservation>,
    pub screenshot: Option<BrowserScreenshot>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BrowserTaskStatus {
    Pending,
    Running,
    WaitingForApproval,
    Completed,
    Failed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserTask {
    pub id: String,
    pub session_id: String,
    pub goal: String,
    pub status: BrowserTaskStatus,
    pub url: String,
    pub plan: Option<BrowserActionPlan>,
    pub actions_taken: Vec<BrowserAction>,
    pub results: Vec<BrowserActionResult>,
    pub summary: Option<String>,
}

#[async_trait::async_trait]
pub trait BrowserProvider: Send + Sync {
    fn kind(&self) -> BrowserProviderKind;
    async fn start_session(&self) -> Result<BrowserSession>;
    async fn close_session(&self, session_id: &str) -> Result<()>;
    async fn execute_action(
        &self,
        session_id: &str,
        action: &BrowserAction,
    ) -> Result<BrowserActionResult>;
    async fn check_health(&self) -> Result<String>;
}

pub struct BrowserSafetyPolicy {
    config: BrowserConfig,
}

impl BrowserSafetyPolicy {
    pub fn new(config: BrowserConfig) -> Self {
        Self { config }
    }

    pub fn is_action_allowed(&self, action: &BrowserActionKind, url: &str) -> bool {
        let risk = action.risk_level(url);
        match risk {
            BrowserRiskLevel::Low => true,
            BrowserRiskLevel::Medium => true,
            BrowserRiskLevel::High => true, // ApprovalGate handles actual blocking
            BrowserRiskLevel::Critical => false,
        }
    }
}

pub struct BrowserAdapterManager {
    config: BrowserConfig,
    provider: Option<Arc<dyn BrowserProvider>>,
    policy: BrowserSafetyPolicy,
    active_sessions: HashMap<String, BrowserSession>,
    tasks: HashMap<String, BrowserTask>,
}

use std::collections::HashMap;

impl BrowserAdapterManager {
    pub fn new(config: BrowserConfig) -> Self {
        let policy = BrowserSafetyPolicy::new(config.clone());

        let provider: Option<Arc<dyn BrowserProvider>> = if !config.enabled {
            None
        } else {
            match config.provider.as_str() {
                "manual_stub" => Some(Arc::new(ManualStubProvider)),
                // Other providers would be instantiated here
                _ => Some(Arc::new(ManualStubProvider)),
            }
        };

        Self {
            config,
            provider,
            policy,
            active_sessions: HashMap::new(),
            tasks: HashMap::new(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.config.enabled && self.provider.is_some()
    }

    pub async fn check_doctor(&self) -> Result<String> {
        if !self.config.enabled {
            return Ok("Browser adapter is disabled in config.".into());
        }

        if let Some(prov) = &self.provider {
            prov.check_health().await
        } else {
            Ok("No provider configured.".into())
        }
    }

    pub async fn open_url(&mut self, url: &str) -> Result<BrowserActionResult> {
        let action = BrowserAction {
            kind: BrowserActionKind::OpenUrl(url.to_string()),
            description: format!("Open URL: {}", url),
        };
        self.execute_action_internal(&action, url).await
    }

    pub async fn screenshot(&mut self, url: &str) -> Result<BrowserActionResult> {
        let action = BrowserAction {
            kind: BrowserActionKind::Screenshot,
            description: "Capture screenshot".to_string(),
        };
        self.execute_action_internal(&action, url).await
    }

    pub async fn read_text(&mut self, url: &str) -> Result<BrowserActionResult> {
        let action = BrowserAction {
            kind: BrowserActionKind::ReadText,
            description: "Read page text".to_string(),
        };
        self.execute_action_internal(&action, url).await
    }

    async fn execute_action_internal(
        &mut self,
        action: &BrowserAction,
        url: &str,
    ) -> Result<BrowserActionResult> {
        if !self.is_enabled() {
            return Err(anyhow!("Browser is disabled"));
        }

        if !self.policy.is_action_allowed(&action.kind, url) {
            return Err(anyhow!("Action blocked by safety policy"));
        }

        if let Some(prov) = &self.provider {
            prov.execute_action("default_session", action).await
        } else {
            Err(anyhow!("No provider active"))
        }
    }
}

// ── Manual Stub Provider ──────────────────────────────────────────────────────

struct ManualStubProvider;

#[async_trait::async_trait]
impl BrowserProvider for ManualStubProvider {
    fn kind(&self) -> BrowserProviderKind {
        BrowserProviderKind::ManualStub
    }

    async fn start_session(&self) -> Result<BrowserSession> {
        Ok(BrowserSession {
            id: "stub_session_1".into(),
            provider: BrowserProviderKind::ManualStub,
            status: BrowserSessionStatus::Active,
            started_at: 0,
        })
    }

    async fn close_session(&self, _session_id: &str) -> Result<()> {
        Ok(())
    }

    async fn execute_action(
        &self,
        _session_id: &str,
        action: &BrowserAction,
    ) -> Result<BrowserActionResult> {
        Ok(BrowserActionResult {
            success: true,
            observation: Some(BrowserObservation {
                text_content: Some(format!("Simulated output for {:?}", action.kind)),
                dom_summary: Some("Simulated DOM".into()),
                console_errors: vec![],
                current_url: "http://localhost:3000".into(),
                page_title: "Stubbed Page".into(),
            }),
            screenshot: None,
            error_message: None,
        })
    }

    async fn check_health(&self) -> Result<String> {
        Ok("ManualStubProvider is healthy and active. (No real browser attached)".into())
    }
}

// ── Phase 11.2: Browser Adapter Interface & Models ──────────────────────────

use crate::approval::RiskLevel;
use crate::capability_registry::BrowserActionKind as RegBrowserActionKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BrowserSafetyDecision {
    Allowed,
    RequiresApproval(String),
    Blocked(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserPreflightResult {
    pub risk_level: RiskLevel,
    pub safety_decision: BrowserSafetyDecision,
    pub warning: Option<String>,
}

pub fn preflight_check(action: &RegBrowserActionKind, url: Option<&str>) -> BrowserPreflightResult {
    let risk = action.default_risk_level();

    // Explicit safety blocklists
    if let Some(target) = url {
        let is_sensitive = target.contains("login")
            || target.contains("signin")
            || target.contains("auth")
            || target.contains("checkout")
            || target.contains("payment")
            || target.contains("captcha");

        if is_sensitive {
            if target.contains("captcha") {
                return BrowserPreflightResult {
                    risk_level: RiskLevel::Critical,
                    safety_decision: BrowserSafetyDecision::Blocked(
                        "CAPTCHA bypass is strictly prohibited by safety policy.".into(),
                    ),
                    warning: None,
                };
            }
            if target.contains("checkout") || target.contains("payment") {
                return BrowserPreflightResult {
                    risk_level: RiskLevel::Critical,
                    safety_decision: BrowserSafetyDecision::Blocked(
                        "Payment and checkout automation is blocked by safety policy.".into(),
                    ),
                    warning: None,
                };
            }
            // For login/auth, block by default unless specifically allowed (which we don't support yet)
            if matches!(
                action,
                RegBrowserActionKind::Fill
                    | RegBrowserActionKind::SubmitForm
                    | RegBrowserActionKind::Click
            ) {
                return BrowserPreflightResult {
                    risk_level: RiskLevel::High,
                    safety_decision: BrowserSafetyDecision::Blocked(
                        "Credential and login automation is blocked by default.".into(),
                    ),
                    warning: None,
                };
            }
        }
    }

    match action {
        RegBrowserActionKind::MonitorPage => {
            return BrowserPreflightResult {
                risk_level: RiskLevel::Critical,
                safety_decision: BrowserSafetyDecision::Blocked(
                    "Hidden background monitoring is prohibited.".into(),
                ),
                warning: None,
            };
        }
        RegBrowserActionKind::Screenshot | RegBrowserActionKind::ExtractText => {
            return BrowserPreflightResult {
                risk_level: risk,
                safety_decision: BrowserSafetyDecision::Allowed,
                warning: Some("Warning: Extractions may capture sensitive PII/credential data visible on screen.".into()),
            };
        }
        RegBrowserActionKind::DownloadFile
        | RegBrowserActionKind::UploadFile
        | RegBrowserActionKind::SubmitForm
        | RegBrowserActionKind::Fill
        | RegBrowserActionKind::Click => {
            return BrowserPreflightResult {
                risk_level: risk,
                safety_decision: BrowserSafetyDecision::RequiresApproval(format!(
                    "{:?} requires explicit ApprovalGate consent.",
                    action
                )),
                warning: None,
            };
        }
        _ => {
            if action.requires_approval() {
                BrowserPreflightResult {
                    risk_level: risk,
                    safety_decision: BrowserSafetyDecision::RequiresApproval(format!(
                        "{:?} requires explicit ApprovalGate consent.",
                        action
                    )),
                    warning: None,
                }
            } else {
                BrowserPreflightResult {
                    risk_level: risk,
                    safety_decision: BrowserSafetyDecision::Allowed,
                    warning: None,
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserActionRequest {
    pub kind: RegBrowserActionKind,
    pub target_url: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BrowserExecutionStatus {
    Planned,
    RequiresApproval,
    Blocked,
    NotImplemented,
    Failed,
    Success,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserActionResponse {
    pub status: BrowserExecutionStatus,
    pub output: Option<String>,
    pub error: Option<String>,
    pub artifact_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserAdapterError(pub String);

impl std::fmt::Display for BrowserAdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BrowserAdapterError: {}", self.0)
    }
}
impl std::error::Error for BrowserAdapterError {}

#[async_trait::async_trait]
pub trait BrowserAdapter: Send + Sync {
    fn name(&self) -> &str;
    fn capabilities(&self) -> Vec<RegBrowserActionKind>;
    async fn prepare_session(&self) -> Result<String, BrowserAdapterError>;
    async fn open_tab(&self, session_id: &str) -> Result<String, BrowserAdapterError>;

    async fn plan_action(
        &self,
        request: &BrowserActionRequest,
    ) -> Result<BrowserPreflightResult, BrowserAdapterError> {
        Ok(preflight_check(
            &request.kind,
            request.target_url.as_deref(),
        ))
    }

    async fn execute_action(
        &self,
        _session_id: &str,
        _tab_id: &str,
        request: &BrowserActionRequest,
    ) -> Result<BrowserActionResponse, BrowserAdapterError>;
    async fn close_session(&self, session_id: &str) -> Result<(), BrowserAdapterError>;
}

/// A fail-closed implementation of BrowserAdapter for Phase 11.2 testing.
pub struct NullBrowserAdapter;

#[async_trait::async_trait]
impl BrowserAdapter for NullBrowserAdapter {
    fn name(&self) -> &str {
        "NullBrowserAdapter"
    }

    fn capabilities(&self) -> Vec<RegBrowserActionKind> {
        vec![]
    }

    async fn prepare_session(&self) -> Result<String, BrowserAdapterError> {
        Ok("null_session".into())
    }

    async fn open_tab(&self, _session_id: &str) -> Result<String, BrowserAdapterError> {
        Ok("null_tab".into())
    }

    async fn execute_action(
        &self,
        _session_id: &str,
        _tab_id: &str,
        request: &BrowserActionRequest,
    ) -> Result<BrowserActionResponse, BrowserAdapterError> {
        let preflight = self.plan_action(request).await?;

        match preflight.safety_decision {
            BrowserSafetyDecision::Blocked(reason) => {
                return Ok(BrowserActionResponse {
                    status: BrowserExecutionStatus::Blocked,
                    output: None,
                    error: Some(reason),
                    artifact_path: None,
                });
            }
            BrowserSafetyDecision::RequiresApproval(_) => {
                // In a real adapter we might return RequiresApproval to trigger the gate,
                // but NullAdapter doesn't execute anyway.
            }
            BrowserSafetyDecision::Allowed => {}
        }

        Ok(BrowserActionResponse {
            status: BrowserExecutionStatus::NotImplemented,
            output: None,
            error: Some(
                "NullBrowserAdapter supports planning only. Execution is NOT IMPLEMENTED.".into(),
            ),
            artifact_path: None,
        })
    }

    async fn close_session(&self, _session_id: &str) -> Result<(), BrowserAdapterError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approval::RiskLevel;
    use crate::capability_registry::BrowserActionKind;

    #[tokio::test]
    async fn test_null_browser_adapter_never_executes() {
        let adapter = NullBrowserAdapter;
        let request = BrowserActionRequest {
            kind: BrowserActionKind::Navigate,
            target_url: Some("https://example.com".to_string()),
            metadata: None,
        };

        let response = adapter
            .execute_action("sess_1", "tab_1", &request)
            .await
            .unwrap();
        assert_eq!(response.status, BrowserExecutionStatus::NotImplemented);
    }

    #[test]
    fn test_navigate_preflight() {
        let result = preflight_check(&BrowserActionKind::Navigate, Some("https://example.com"));
        assert_eq!(result.risk_level, RiskLevel::Medium);
        assert!(matches!(
            result.safety_decision,
            BrowserSafetyDecision::Allowed
        ));
    }

    #[test]
    fn test_click_fill_submit_require_approval() {
        let actions = [
            BrowserActionKind::Click,
            BrowserActionKind::Fill,
            BrowserActionKind::SubmitForm,
        ];
        for action in actions {
            let result = preflight_check(&action, Some("https://example.com/form"));
            assert!(matches!(
                result.safety_decision,
                BrowserSafetyDecision::RequiresApproval(_)
            ));
        }
    }

    #[test]
    fn test_login_automation_blocked() {
        let result = preflight_check(&BrowserActionKind::Fill, Some("https://example.com/login"));
        assert!(matches!(
            result.safety_decision,
            BrowserSafetyDecision::Blocked(_)
        ));

        let result2 = preflight_check(
            &BrowserActionKind::SubmitForm,
            Some("https://example.com/auth"),
        );
        assert!(matches!(
            result2.safety_decision,
            BrowserSafetyDecision::Blocked(_)
        ));
    }

    #[test]
    fn test_captcha_bypass_blocked() {
        let result = preflight_check(
            &BrowserActionKind::Click,
            Some("https://example.com/verify-captcha"),
        );
        assert!(matches!(
            result.safety_decision,
            BrowserSafetyDecision::Blocked(_)
        ));
        assert_eq!(result.risk_level, RiskLevel::Critical);
    }

    #[test]
    fn test_payment_checkout_blocked() {
        let result = preflight_check(&BrowserActionKind::Fill, Some("https://shop.com/checkout"));
        assert!(matches!(
            result.safety_decision,
            BrowserSafetyDecision::Blocked(_)
        ));
        assert_eq!(result.risk_level, RiskLevel::Critical);
    }

    #[test]
    fn test_download_upload_require_approval() {
        let result_dl = preflight_check(
            &BrowserActionKind::DownloadFile,
            Some("https://example.com/file.zip"),
        );
        assert!(matches!(
            result_dl.safety_decision,
            BrowserSafetyDecision::RequiresApproval(_)
        ));

        let result_ul = preflight_check(
            &BrowserActionKind::UploadFile,
            Some("https://example.com/upload"),
        );
        assert!(matches!(
            result_ul.safety_decision,
            BrowserSafetyDecision::RequiresApproval(_)
        ));
    }

    #[test]
    fn test_screenshot_warns_sensitive_content() {
        let result = preflight_check(
            &BrowserActionKind::Screenshot,
            Some("https://example.com/dashboard"),
        );
        assert!(result.warning.is_some());
        assert!(result.warning.unwrap().contains("PII"));
        assert!(matches!(
            result.safety_decision,
            BrowserSafetyDecision::Allowed
        ));
    }

    #[test]
    fn test_monitor_page_blocked() {
        let result = preflight_check(&BrowserActionKind::MonitorPage, Some("https://example.com"));
        assert!(matches!(
            result.safety_decision,
            BrowserSafetyDecision::Blocked(_)
        ));
        assert_eq!(result.risk_level, RiskLevel::Critical);
    }
}
