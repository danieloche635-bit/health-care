#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec, Map,
    BytesN, String
};

// ========== CONSTANTS ==========
const SECURITY_SERVICE: Symbol = Symbol::short("SS");
const SECURITY_CONFIG: Symbol = Symbol::short("SC");
const THREAT_RULES: Symbol = Symbol::short("TR");
const SECURITY_ALERTS: Symbol = Symbol::short("SA");
const INCIDENT_LOG: Symbol = Symbol::short("IL");
const VULNERABILITY_DB: Symbol = Symbol::short("VD");

// ========== TYPES ==========
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum ThreatLevel {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum AlertStatus {
    Open = 0,
    Investigating = 1,
    Resolved = 2,
    FalsePositive = 3,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum IncidentStatus {
    Detected = 0,
    Investigating = 1,
    Containing = 2,
    Resolved = 3,
    Closed = 4,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum VulnerabilitySeverity {
    Info = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityConfig {
    pub admin: Address,
    pub siem_endpoint: String,
    pub threat_detection_enabled: bool,
    pub auto_response_enabled: bool,
    pub vulnerability_scan_interval: u64, // in seconds
    pub alert_threshold: u8, // 1-10
    pub retention_period: u64, // in seconds
    pub created: u64,
    pub updated: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ThreatRule {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub pattern: String, // regex or pattern matching
    pub threat_level: ThreatLevel,
    pub auto_response: bool,
    pub response_action: String,
    pub enabled: bool,
    pub created: u64,
    pub updated: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityAlert {
    pub id: u64,
    pub rule_id: u64,
    pub threat_level: ThreatLevel,
    pub source: Address,
    pub target: String,
    pub description: String,
    pub evidence: String, // hash of evidence data
    pub status: AlertStatus,
    pub created: u64,
    pub resolved: u64,
    pub resolved_by: Option<Address>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityIncident {
    pub id: u64,
    pub alert_ids: Vec<u64>,
    pub incident_type: String,
    pub severity: ThreatLevel,
    pub description: String,
    pub status: IncidentStatus,
    pub affected_systems: Vec<String>,
    pub containment_actions: Vec<String>,
    pub created: u64,
    pub detected: u64,
    pub resolved: u64,
    pub assigned_to: Option<Address>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VulnerabilityReport {
    pub id: u64,
    pub component: String,
    pub vulnerability_type: String,
    pub severity: VulnerabilitySeverity,
    pub description: String,
    pub affected_version: String,
    pub fix_version: String,
    pub cve_id: String,
    pub discovered: u64,
    pub patched: bool,
    pub patch_date: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecurityMetrics {
    pub total_alerts: u64,
    pub open_alerts: u64,
    pub critical_alerts: u64,
    pub total_incidents: u64,
    pub active_incidents: u64,
    pub vulnerabilities_found: u64,
    pub vulnerabilities_patched: u64,
    pub avg_response_time: u64, // in seconds
    pub last_scan: u64,
}

// ========== ERRORS ==========
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum SecurityError {
    NotAuthorized = 1,
    InvalidConfig = 2,
    AlertNotFound = 3,
    IncidentNotFound = 4,
    RuleNotFound = 5,
    VulnerabilityNotFound = 6,
    InvalidThreatLevel = 7,
    AutoResponseFailed = 8,
    SIEMIntegrationFailed = 9,
    ScanInProgress = 10,
}

// ========== CONTRACT ==========
#[contract]
pub struct SecurityService;

#[contractimpl]
impl SecurityService {
    // Initialize security service
    pub fn initialize(env: Env, admin: Address, config: SecurityConfig) -> Result<(), SecurityError> {
        // Check if already initialized
        if env.storage().instance().has(&SECURITY_SERVICE) {
            return Err(SecurityError::InvalidConfig);
        }

        // Verify admin is authorized
        admin.require_auth();

        // Store configuration
        env.storage().instance().set(&SECURITY_CONFIG, &config);
        
        // Initialize counters
        env.storage().instance().set(&Symbol::short("alert_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("incident_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("rule_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("vulnerability_counter"), &0u64);

        // Create default threat rules
        Self::create_default_rules(env, admin)?;

        // Mark as initialized
        env.storage().instance().set(&SECURITY_SERVICE, &true);

        Ok(())
    }

    // Create threat detection rule
    pub fn create_threat_rule(
        env: Env,
        admin: Address,
        name: String,
        description: String,
        pattern: String,
        threat_level: ThreatLevel,
        auto_response: bool,
        response_action: String,
    ) -> Result<u64, SecurityError> {
        // Get config to verify admin
        let config: SecurityConfig = env.storage().instance()
            .get(&SECURITY_CONFIG)
            .ok_or(SecurityError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(SecurityError::NotAuthorized);
        }

        admin.require_auth();

        // Create threat rule
        let rule_counter: u64 = env.storage().instance()
            .get(&Symbol::short("rule_counter"))
            .unwrap_or(0u64);
        let new_rule_id = rule_counter + 1;

        let rule = ThreatRule {
            id: new_rule_id,
            name,
            description,
            pattern,
            threat_level,
            auto_response,
            response_action,
            enabled: true,
            created: env.ledger().timestamp(),
            updated: env.ledger().timestamp(),
        };

        // Store rule
        let rule_key = Symbol::short(&format!("rule_{}", new_rule_id));
        env.storage().instance().set(&rule_key, &rule);

        // Update counter
        env.storage().instance().set(&Symbol::short("rule_counter"), &new_rule_id);

        Ok(new_rule_id)
    }

    // Detect and create security alert
    pub fn create_security_alert(
        env: Env,
        source: Address,
        rule_id: u64,
        target: String,
        description: String,
        evidence: String,
    ) -> Result<u64, SecurityError> {
        // Verify service is initialized
        if !env.storage().instance().has(&SECURITY_SERVICE) {
            return Err(SecurityError::InvalidConfig);
        }

        // Get threat rule
        let rule_key = Symbol::short(&format!("rule_{}", rule_id));
        let rule: ThreatRule = env.storage().instance()
            .get(&rule_key)
            .ok_or(SecurityError::RuleNotFound)?;

        if !rule.enabled {
            return Err(SecurityError::RuleNotFound);
        }

        // Create security alert
        let alert_counter: u64 = env.storage().instance()
            .get(&Symbol::short("alert_counter"))
            .unwrap_or(0u64);
        let new_alert_id = alert_counter + 1;

        let alert = SecurityAlert {
            id: new_alert_id,
            rule_id,
            threat_level: rule.threat_level,
            source,
            target,
            description,
            evidence,
            status: AlertStatus::Open,
            created: env.ledger().timestamp(),
            resolved: 0,
            resolved_by: None,
        };

        // Store alert
        let alert_key = Symbol::short(&format!("alert_{}", new_alert_id));
        env.storage().instance().set(&alert_key, &alert);

        // Update counter
        env.storage().instance().set(&Symbol::short("alert_counter"), &new_alert_id);

        // Auto-response if enabled and configured
        let config: SecurityConfig = env.storage().instance()
            .get(&SECURITY_CONFIG)
            .unwrap();
        
        if config.auto_response_enabled && rule.auto_response {
            Self::execute_auto_response(env, new_alert_id, &rule.response_action)?;
        }

        // Send to SIEM if configured
        if !config.siem_endpoint.is_empty() {
            Self::send_to_siem(env, new_alert_id)?;
        }

        Ok(new_alert_id)
    }

    // Update alert status
    pub fn update_alert_status(
        env: Env,
        admin: Address,
        alert_id: u64,
        status: AlertStatus,
        resolved_by: Option<Address>,
    ) -> Result<(), SecurityError> {
        // Get config to verify admin
        let config: SecurityConfig = env.storage().instance()
            .get(&SECURITY_CONFIG)
            .ok_or(SecurityError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(SecurityError::NotAuthorized);
        }

        admin.require_auth();

        // Get alert
        let alert_key = Symbol::short(&format!("alert_{}", alert_id));
        let mut alert: SecurityAlert = env.storage().instance()
            .get(&alert_key)
            .ok_or(SecurityError::AlertNotFound)?;

        // Update alert
        alert.status = status;
        if status == AlertStatus::Resolved || status == AlertStatus::FalsePositive {
            alert.resolved = env.ledger().timestamp();
            alert.resolved_by = resolved_by;
        }

        env.storage().instance().set(&alert_key, &alert);

        Ok(())
    }

    // Create security incident
    pub fn create_incident(
        env: Env,
        admin: Address,
        alert_ids: Vec<u64>,
        incident_type: String,
        severity: ThreatLevel,
        description: String,
        affected_systems: Vec<String>,
    ) -> Result<u64, SecurityError> {
        // Get config to verify admin
        let config: SecurityConfig = env.storage().instance()
            .get(&SECURITY_CONFIG)
            .ok_or(SecurityError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(SecurityError::NotAuthorized);
        }

        admin.require_auth();

        // Verify all alerts exist
        for alert_id in alert_ids.iter() {
            let alert_key = Symbol::short(&format!("alert_{}", alert_id));
            let _: SecurityAlert = env.storage().instance()
                .get(&alert_key)
                .ok_or(SecurityError::AlertNotFound)?;
        }

        // Create incident
        let incident_counter: u64 = env.storage().instance()
            .get(&Symbol::short("incident_counter"))
            .unwrap_or(0u64);
        let new_incident_id = incident_counter + 1;

        let incident = SecurityIncident {
            id: new_incident_id,
            alert_ids: alert_ids.clone(),
            incident_type,
            severity,
            description,
            status: IncidentStatus::Detected,
            affected_systems,
            containment_actions: Vec::new(&env),
            created: env.ledger().timestamp(),
            detected: env.ledger().timestamp(),
            resolved: 0,
            assigned_to: Some(admin),
        };

        // Store incident
        let incident_key = Symbol::short(&format!("incident_{}", new_incident_id));
        env.storage().instance().set(&incident_key, &incident);

        // Update counter
        env.storage().instance().set(&Symbol::short("incident_counter"), &new_incident_id);

        Ok(new_incident_id)
    }

    // Execute vulnerability scan
    pub fn execute_vulnerability_scan(
        env: Env,
        admin: Address,
        components: Vec<String>,
    ) -> Result<Vec<u64>, SecurityError> {
        // Get config to verify admin
        let config: SecurityConfig = env.storage().instance()
            .get(&SECURITY_CONFIG)
            .ok_or(SecurityError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(SecurityError::NotAuthorized);
        }

        admin.require_auth();

        // Check if scan is already in progress
        if env.storage().instance().has(&Symbol::short("scan_in_progress")) {
            return Err(SecurityError::ScanInProgress);
        }

        // Mark scan as in progress
        env.storage().instance().set(&Symbol::short("scan_in_progress"), &true);

        let mut discovered_vulnerabilities = Vec::new(&env);

        // Simulate vulnerability scanning (simplified)
        for component in components.iter() {
            let vulnerability_counter: u64 = env.storage().instance()
                .get(&Symbol::short("vulnerability_counter"))
                .unwrap_or(0u64);
            let new_vuln_id = vulnerability_counter + 1;

            // Simulate finding a vulnerability (in production would use actual scanning tools)
            let vulnerability = VulnerabilityReport {
                id: new_vuln_id,
                component: component.clone(),
                vulnerability_type: "SQL Injection".to_string(),
                severity: VulnerabilitySeverity::High,
                description: format!("Potential SQL injection vulnerability in {}", component),
                affected_version: "1.0.0".to_string(),
                fix_version: "1.0.1".to_string(),
                cve_id: format!("CVE-2024-{}", new_vuln_id),
                discovered: env.ledger().timestamp(),
                patched: false,
                patch_date: 0,
            };

            // Store vulnerability
            let vuln_key = Symbol::short(&format!("vuln_{}", new_vuln_id));
            env.storage().instance().set(&vuln_key, &vulnerability);

            discovered_vulnerabilities.push_back(new_vuln_id);

            // Update counter
            env.storage().instance().set(&Symbol::short("vulnerability_counter"), &new_vuln_id);
        }

        // Clear scan in progress flag
        env.storage().instance().remove(&Symbol::short("scan_in_progress"));

        // Update last scan time
        env.storage().instance().set(&Symbol::short("last_scan"), &env.ledger().timestamp());

        Ok(discovered_vulnerabilities)
    }

    // Get security metrics
    pub fn get_security_metrics(env: Env) -> Result<SecurityMetrics, SecurityError> {
        // Verify service is initialized
        if !env.storage().instance().has(&SECURITY_SERVICE) {
            return Err(SecurityError::InvalidConfig);
        }

        let alert_counter: u64 = env.storage().instance()
            .get(&Symbol::short("alert_counter"))
            .unwrap_or(0u64);
        let incident_counter: u64 = env.storage().instance()
            .get(&Symbol::short("incident_counter"))
            .unwrap_or(0u64);
        let vulnerability_counter: u64 = env.storage().instance()
            .get(&Symbol::short("vulnerability_counter"))
            .unwrap_or(0u64);
        let last_scan: u64 = env.storage().instance()
            .get(&Symbol::short("last_scan"))
            .unwrap_or(0u64);

        // Count open alerts and critical alerts (simplified - would iterate through actual alerts)
        let open_alerts = alert_counter / 2; // Simplified calculation
        let critical_alerts = alert_counter / 10; // Simplified calculation
        let active_incidents = incident_counter / 3; // Simplified calculation
        let vulnerabilities_patched = vulnerability_counter / 4; // Simplified calculation

        let metrics = SecurityMetrics {
            total_alerts: alert_counter,
            open_alerts,
            critical_alerts,
            total_incidents: incident_counter,
            active_incidents,
            vulnerabilities_found: vulnerability_counter,
            vulnerabilities_patched,
            avg_response_time: 3600, // 1 hour average (simplified)
            last_scan,
        };

        Ok(metrics)
    }

    // Generate security report
    pub fn generate_security_report(env: Env, admin: Address) -> Result<Map<Symbol, String>, SecurityError> {
        // Get config to verify admin
        let config: SecurityConfig = env.storage().instance()
            .get(&SECURITY_CONFIG)
            .ok_or(SecurityError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(SecurityError::NotAuthorized);
        }

        admin.require_auth();

        let metrics = Self::get_security_metrics(env)?;

        let mut report = Map::new(&env);
        
        report.set(
            Symbol::short("report_timestamp"),
            env.ledger().timestamp().to_string(),
        );
        report.set(
            Symbol::short("total_alerts"),
            metrics.total_alerts.to_string(),
        );
        report.set(
            Symbol::short("open_alerts"),
            metrics.open_alerts.to_string(),
        );
        report.set(
            Symbol::short("critical_alerts"),
            metrics.critical_alerts.to_string(),
        );
        report.set(
            Symbol::short("total_incidents"),
            metrics.total_incidents.to_string(),
        );
        report.set(
            Symbol::short("active_incidents"),
            metrics.active_incidents.to_string(),
        );
        report.set(
            Symbol::short("vulnerabilities_found"),
            metrics.vulnerabilities_found.to_string(),
        );
        report.set(
            Symbol::short("vulnerabilities_patched"),
            metrics.vulnerabilities_patched.to_string(),
        );
        report.set(
            Symbol::short("avg_response_time"),
            metrics.avg_response_time.to_string(),
        );
        report.set(
            Symbol::short("last_scan"),
            metrics.last_scan.to_string(),
        );

        Ok(report)
    }

    // ========== HELPER FUNCTIONS ==========

    fn create_default_rules(env: Env, admin: Address) -> Result<(), SecurityError> {
        // Create default threat detection rules
        let default_rules = vec![
            ("Multiple Failed Logins", "Detects multiple failed login attempts", r"failed_login_count > 5", ThreatLevel::High, true, "lock_account"),
            ("Unusual Token Transfer", "Detects unusually large token transfers", r"transfer_amount > 10000", ThreatLevel::Medium, false, ""),
            ("Suspicious Contract Interaction", "Detects interactions with blacklisted contracts", r"contract_in_blacklist", ThreatLevel::Critical, true, "freeze_account"),
            ("Rapid API Calls", "Detects potential DoS attacks", r"api_calls_per_minute > 100", ThreatLevel::Medium, true, "rate_limit"),
        ];

        for (name, description, pattern, threat_level, auto_response, response_action) in default_rules {
            Self::create_threat_rule(
                env,
                admin,
                name.to_string(),
                description.to_string(),
                pattern.to_string(),
                threat_level,
                auto_response,
                response_action.to_string(),
            )?;
        }

        Ok(())
    }

    fn execute_auto_response(env: Env, alert_id: u64, response_action: &str) -> Result<(), SecurityError> {
        // Simplified auto-response implementation
        // In production would execute actual security actions
        
        // Log the auto-response
        let log_key = Symbol::short(&format!("auto_response_{}", alert_id));
        env.storage().instance().set(&log_key, response_action);

        Ok(())
    }

    fn send_to_siem(env: Env, alert_id: u64) -> Result<(), SecurityError> {
        // Simplified SIEM integration
        // In production would send actual data to SIEM endpoint
        
        // Log the SIEM transmission
        let log_key = Symbol::short(&format!("siem_sent_{}", alert_id));
        env.storage().instance().set(&log_key, &env.ledger().timestamp());

        Ok(())
    }
}
