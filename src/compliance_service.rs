#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec, Map,
    BytesN, String
};

// ========== CONSTANTS ==========
const COMPLIANCE_SERVICE: Symbol = Symbol::short("CS");
const COMPLIANCE_CONFIG: Symbol = Symbol::short("CC");
const REGULATORY_RULES: Symbol = Symbol::short("RR");
const COMPLIANCE_REPORTS: Symbol = Symbol::short("CR");
const VIOLATION_ALERTS: Symbol = Symbol::short("VA");
const AUDIT_TRAIL: Symbol = Symbol::short("AT");

// ========== TYPES ==========
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum ComplianceStatus {
    Compliant = 0,
    NonCompliant = 1,
    PendingReview = 2,
    Exempt = 3,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum ViolationSeverity {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum RuleCategory {
    DataPrivacy = 0,
    Security = 1,
    Financial = 2,
    Healthcare = 3,
    Accessibility = 4,
    Reporting = 5,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum RegulationType {
    HIPAA = 0,
    GDPR = 1,
    PCI_DSS = 2,
    SOX = 3,
    ISO27001 = 4,
    NIST = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComplianceConfig {
    pub admin: Address,
    pub monitoring_enabled: bool,
    pub auto_enforcement: bool,
    pub alert_threshold: ViolationSeverity,
    pub reporting_interval: u64, // in seconds
    pub retention_period: u64, // in seconds
    pub audit_enabled: bool,
    pub supported_regulations: Vec<RegulationType>,
    pub created: u64,
    pub updated: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegulatoryRule {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub regulation_type: RegulationType,
    pub category: RuleCategory,
    pub requirement: String, // Specific requirement text
    pub validation_logic: String, // Simplified validation logic
    pub severity: ViolationSeverity,
    pub enabled: bool,
    pub mandatory: bool,
    pub created: u64,
    pub updated: u64,
    pub last_checked: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComplianceReport {
    pub id: u64,
    pub report_type: String,
    pub period_start: u64,
    pub period_end: u64,
    pub total_rules_checked: u64,
    pub compliant_rules: u64,
    pub non_compliant_rules: u64,
    pub violations: Vec<u64>, // Violation IDs
    pub overall_status: ComplianceStatus,
    pub generated_by: Address,
    pub generated_at: u64,
    pub report_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViolationAlert {
    pub id: u64,
    pub rule_id: u64,
    pub severity: ViolationSeverity,
    pub description: String,
    pub affected_component: String,
    pub evidence: String, // Hash of evidence data
    pub detected_at: u64,
    pub status: ComplianceStatus,
    pub assigned_to: Option<Address>,
    pub resolved_at: u64,
    pub resolution_notes: Option<String>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditTrailEntry {
    pub id: u64,
    pub action: String,
    pub actor: Address,
    pub component: String,
    pub details: String,
    pub timestamp: u64,
    pub compliance_impact: bool,
    pub related_rule_id: Option<u64>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComplianceMetrics {
    pub total_rules: u64,
    pub active_rules: u64,
    pub total_violations: u64,
    pub open_violations: u64,
    pub critical_violations: u64,
    pub avg_resolution_time: u64, // in seconds
    pub compliance_score: f32, // 0.0 to 1.0
    pub last_audit: u64,
    pub trend_data: Vec<f32>, // Historical compliance scores
}

// ========== ERRORS ==========
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum ComplianceError {
    NotAuthorized = 1,
    InvalidConfig = 2,
    RuleNotFound = 3,
    ReportNotFound = 4,
    ViolationNotFound = 5,
    InvalidRegulation = 6,
    EnforcementFailed = 7,
    ReportGenerationFailed = 8,
    AuditTrailError = 9,
}

// ========== CONTRACT ==========
#[contract]
pub struct ComplianceService;

#[contractimpl]
impl ComplianceService {
    // Initialize compliance service
    pub fn initialize(env: Env, admin: Address, config: ComplianceConfig) -> Result<(), ComplianceError> {
        // Check if already initialized
        if env.storage().instance().has(&COMPLIANCE_SERVICE) {
            return Err(ComplianceError::InvalidConfig);
        }

        // Verify admin is authorized
        admin.require_auth();

        // Store configuration
        env.storage().instance().set(&COMPLIANCE_CONFIG, &config);
        
        // Initialize counters
        env.storage().instance().set(&Symbol::short("rule_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("report_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("violation_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("audit_counter"), &0u64);

        // Create default regulatory rules
        Self::create_default_rules(env, admin)?;

        // Mark as initialized
        env.storage().instance().set(&COMPLIANCE_SERVICE, &true);

        Ok(())
    }

    // Create regulatory rule
    pub fn create_regulatory_rule(
        env: Env,
        admin: Address,
        name: String,
        description: String,
        regulation_type: RegulationType,
        category: RuleCategory,
        requirement: String,
        validation_logic: String,
        severity: ViolationSeverity,
        mandatory: bool,
    ) -> Result<u64, ComplianceError> {
        // Get config to verify admin
        let config: ComplianceConfig = env.storage().instance()
            .get(&COMPLIANCE_CONFIG)
            .ok_or(ComplianceError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(ComplianceError::NotAuthorized);
        }

        admin.require_auth();

        // Verify regulation type is supported
        if !config.supported_regulations.contains(&regulation_type) {
            return Err(ComplianceError::InvalidRegulation);
        }

        // Create rule
        let rule_counter: u64 = env.storage().instance()
            .get(&Symbol::short("rule_counter"))
            .unwrap_or(0u64);
        let new_rule_id = rule_counter + 1;

        let rule = RegulatoryRule {
            id: new_rule_id,
            name,
            description,
            regulation_type,
            category,
            requirement,
            validation_logic,
            severity,
            enabled: true,
            mandatory,
            created: env.ledger().timestamp(),
            updated: env.ledger().timestamp(),
            last_checked: 0,
        };

        // Store rule
        let rule_key = Symbol::short(&format!("rule_{}", new_rule_id));
        env.storage().instance().set(&rule_key, &rule);

        // Update counter
        env.storage().instance().set(&Symbol::short("rule_counter"), &new_rule_id);

        // Log rule creation
        Self::log_audit_trail(
            env,
            "rule_created".to_string(),
            admin,
            "compliance_service".to_string(),
            format!("Created rule: {}", rule.name),
            true,
            Some(new_rule_id),
        );

        Ok(new_rule_id)
    }

    // Update regulatory rule
    pub fn update_regulatory_rule(
        env: Env,
        admin: Address,
        rule_id: u64,
        validation_logic: String,
        enabled: bool,
    ) -> Result<(), ComplianceError> {
        // Get config to verify admin
        let config: ComplianceConfig = env.storage().instance()
            .get(&COMPLIANCE_CONFIG)
            .ok_or(ComplianceError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(ComplianceError::NotAuthorized);
        }

        admin.require_auth();

        // Get existing rule
        let rule_key = Symbol::short(&format!("rule_{}", rule_id));
        let mut rule: RegulatoryRule = env.storage().instance()
            .get(&rule_key)
            .ok_or(ComplianceError::RuleNotFound)?;

        // Update rule
        rule.validation_logic = validation_logic;
        rule.enabled = enabled;
        rule.updated = env.ledger().timestamp();

        env.storage().instance().set(&rule_key, &rule);

        // Log rule update
        Self::log_audit_trail(
            env,
            "rule_updated".to_string(),
            admin,
            "compliance_service".to_string(),
            format!("Updated rule: {}", rule.name),
            true,
            Some(rule_id),
        );

        Ok(())
    }

    // Execute compliance check
    pub fn execute_compliance_check(
        env: Env,
        admin: Address,
        component: String,
        evidence_data: String,
    ) -> Result<Vec<u64>, ComplianceError> {
        // Get config to verify admin
        let config: ComplianceConfig = env.storage().instance()
            .get(&COMPLIANCE_CONFIG)
            .ok_or(ComplianceError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(ComplianceError::NotAuthorized);
        }

        admin.require_auth();

        let mut detected_violations = Vec::new(&env);
        let rule_counter: u64 = env.storage().instance()
            .get(&Symbol::short("rule_counter"))
            .unwrap_or(0u64);

        // Check all active rules
        for rule_id in 1..=rule_counter {
            let rule_key = Symbol::short(&format!("rule_{}", rule_id));
            if let Some(mut rule): RegulatoryRule = env.storage().instance().get(&rule_key) {
                if rule.enabled {
                    // Simplified compliance check
                    let is_compliant = Self::evaluate_rule_compliance(env, &rule, &component, &evidence_data);
                    
                    rule.last_checked = env.ledger().timestamp();
                    env.storage().instance().set(&rule_key, &rule);

                    if !is_compliant {
                        // Create violation alert
                        let violation_id = Self::create_violation_alert(
                            env,
                            rule_id,
                            rule.severity,
                            format!("Violation of rule: {}", rule.name),
                            component.clone(),
                            Self::hash_evidence(env, &evidence_data),
                        )?;
                        
                        detected_violations.push_back(violation_id);

                        // Auto-enforcement if enabled
                        if config.auto_enforcement && rule.severity >= config.alert_threshold {
                            Self::enforce_compliance(env, violation_id, &rule)?;
                        }
                    }
                }
            }
        }

        // Log compliance check
        Self::log_audit_trail(
            env,
            "compliance_check".to_string(),
            admin,
            component,
            format!("Checked {} rules, found {} violations", rule_counter, detected_violations.len()),
            true,
            None,
        );

        Ok(detected_violations)
    }

    // Create violation alert
    pub fn create_violation_alert(
        env: Env,
        rule_id: u64,
        severity: ViolationSeverity,
        description: String,
        affected_component: String,
        evidence: String,
    ) -> Result<u64, ComplianceError> {
        // Get rule to verify it exists
        let rule_key = Symbol::short(&format!("rule_{}", rule_id));
        let _: RegulatoryRule = env.storage().instance()
            .get(&rule_key)
            .ok_or(ComplianceError::RuleNotFound)?;

        // Create violation alert
        let violation_counter: u64 = env.storage().instance()
            .get(&Symbol::short("violation_counter"))
            .unwrap_or(0u64);
        let new_violation_id = violation_counter + 1;

        let violation = ViolationAlert {
            id: new_violation_id,
            rule_id,
            severity,
            description,
            affected_component,
            evidence,
            detected_at: env.ledger().timestamp(),
            status: ComplianceStatus::NonCompliant,
            assigned_to: None,
            resolved_at: 0,
            resolution_notes: None,
        };

        // Store violation
        let violation_key = Symbol::short(&format!("violation_{}", new_violation_id));
        env.storage().instance().set(&violation_key, &violation);

        // Update counter
        env.storage().instance().set(&Symbol::short("violation_counter"), &new_violation_id);

        Ok(new_violation_id)
    }

    // Resolve violation
    pub fn resolve_violation(
        env: Env,
        admin: Address,
        violation_id: u64,
        resolution_notes: String,
    ) -> Result<(), ComplianceError> {
        // Get config to verify admin
        let config: ComplianceConfig = env.storage().instance()
            .get(&COMPLIANCE_CONFIG)
            .ok_or(ComplianceError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(ComplianceError::NotAuthorized);
        }

        admin.require_auth();

        // Get violation
        let violation_key = Symbol::short(&format!("violation_{}", violation_id));
        let mut violation: ViolationAlert = env.storage().instance()
            .get(&violation_key)
            .ok_or(ComplianceError::ViolationNotFound)?;

        // Update violation
        violation.status = ComplianceStatus::Compliant;
        violation.resolved_at = env.ledger().timestamp();
        violation.resolution_notes = Some(resolution_notes);
        violation.assigned_to = Some(admin);

        env.storage().instance().set(&violation_key, &violation);

        // Log resolution
        Self::log_audit_trail(
            env,
            "violation_resolved".to_string(),
            admin,
            violation.affected_component.clone(),
            format!("Resolved violation {}: {}", violation_id, violation.description),
            true,
            Some(violation.rule_id),
        );

        Ok(())
    }

    // Generate compliance report
    pub fn generate_compliance_report(
        env: Env,
        admin: Address,
        report_type: String,
        period_start: u64,
        period_end: u64,
    ) -> Result<u64, ComplianceError> {
        // Get config to verify admin
        let config: ComplianceConfig = env.storage().instance()
            .get(&COMPLIANCE_CONFIG)
            .ok_or(ComplianceError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(ComplianceError::NotAuthorized);
        }

        admin.require_auth();

        // Collect compliance data
        let (total_rules, compliant_rules, non_compliant_rules, violations) = 
            Self::collect_compliance_data(env, period_start, period_end);

        // Determine overall status
        let overall_status = if non_compliant_rules == 0 {
            ComplianceStatus::Compliant
        } else if non_compliant_rules <= total_rules / 10 {
            ComplianceStatus::PendingReview
        } else {
            ComplianceStatus::NonCompliant
        };

        // Create report
        let report_counter: u64 = env.storage().instance()
            .get(&Symbol::short("report_counter"))
            .unwrap_or(0u64);
        let new_report_id = report_counter + 1;

        let report_data = format!(
            "Report: {} | Period: {}-{} | Total Rules: {} | Compliant: {} | Non-Compliant: {}",
            report_type, period_start, period_end, total_rules, compliant_rules, non_compliant_rules
        );
        let report_hash = Self::hash_evidence(env, &report_data);

        let report = ComplianceReport {
            id: new_report_id,
            report_type,
            period_start,
            period_end,
            total_rules_checked: total_rules,
            compliant_rules,
            non_compliant_rules,
            violations,
            overall_status,
            generated_by: admin,
            generated_at: env.ledger().timestamp(),
            report_hash,
        };

        // Store report
        let report_key = Symbol::short(&format!("report_{}", new_report_id));
        env.storage().instance().set(&report_key, &report);

        // Update counter
        env.storage().instance().set(&Symbol::short("report_counter"), &new_report_id);

        // Log report generation
        Self::log_audit_trail(
            env,
            "report_generated".to_string(),
            admin,
            "compliance_service".to_string(),
            format!("Generated {} compliance report", report_type),
            true,
            None,
        );

        Ok(new_report_id)
    }

    // Get compliance metrics
    pub fn get_compliance_metrics(env: Env) -> Result<ComplianceMetrics, ComplianceError> {
        // Verify service is initialized
        if !env.storage().instance().has(&COMPLIANCE_SERVICE) {
            return Err(ComplianceError::InvalidConfig);
        }

        let rule_counter: u64 = env.storage().instance()
            .get(&Symbol::short("rule_counter"))
            .unwrap_or(0u64);
        let violation_counter: u64 = env.storage().instance()
            .get(&Symbol::short("violation_counter"))
            .unwrap_or(0u64);

        // Simplified metrics calculation
        let active_rules = rule_counter;
        let open_violations = violation_counter / 2;
        let critical_violations = violation_counter / 10;
        let compliant_rules = active_rules - open_violations;
        let compliance_score = if active_rules > 0 {
            compliant_rules as f32 / active_rules as f32
        } else {
            1.0
        };

        let metrics = ComplianceMetrics {
            total_rules: rule_counter,
            active_rules,
            total_violations: violation_counter,
            open_violations,
            critical_violations,
            avg_resolution_time: 86400, // 24 hours average
            compliance_score,
            last_audit: env.ledger().timestamp(),
            trend_data: Vec::new(&env), // Would calculate historical data
        };

        Ok(metrics)
    }

    // ========== HELPER FUNCTIONS ==========

    fn create_default_rules(env: Env, admin: Address) -> Result<(), ComplianceError> {
        // Create default HIPAA rules
        let hipaa_rules = vec![
            ("PHI Protection", "Protect Protected Health Information", RegulationType::HIPAA, RuleCategory::DataPrivacy, "Encrypt all PHI data", "data_encryption_check", ViolationSeverity::Critical, true),
            ("Access Control", "Implement proper access controls", RegulationType::HIPAA, RuleCategory::Security, "Role-based access control", "access_control_check", ViolationSeverity::High, true),
            ("Audit Logging", "Maintain comprehensive audit logs", RegulationType::HIPAA, RuleCategory::Reporting, "Log all access to PHI", "audit_log_check", ViolationSeverity::Medium, true),
        ];

        for (name, description, regulation_type, category, requirement, validation_logic, severity, mandatory) in hipaa_rules {
            Self::create_regulatory_rule(
                env,
                admin,
                name.to_string(),
                description.to_string(),
                regulation_type,
                category,
                requirement.to_string(),
                validation_logic.to_string(),
                severity,
                mandatory,
            )?;
        }

        Ok(())
    }

    fn evaluate_rule_compliance(env: Env, rule: &RegulatoryRule, component: &str, evidence_data: &str) -> bool {
        // Simplified rule evaluation
        // In production would implement actual validation logic based on rule.validation_logic
        
        match rule.category {
            RuleCategory::DataPrivacy => {
                // Check if data is properly encrypted
                evidence_data.contains("encrypted") || evidence_data.contains("secure")
            }
            RuleCategory::Security => {
                // Check if security measures are in place
                evidence_data.contains("auth") || evidence_data.contains("access_control")
            }
            RuleCategory::Financial => {
                // Check financial compliance
                evidence_data.contains("audit") || evidence_data.contains("compliance")
            }
            RuleCategory::Healthcare => {
                // Check healthcare-specific compliance
                evidence_data.contains("hipaa") || evidence_data.contains("phi")
            }
            RuleCategory::Accessibility => {
                // Check accessibility compliance
                evidence_data.contains("accessible") || evidence_data.contains("wcag")
            }
            RuleCategory::Reporting => {
                // Check reporting requirements
                evidence_data.contains("report") || evidence_data.contains("log")
            }
        }
    }

    fn enforce_compliance(env: Env, violation_id: u64, rule: &RegulatoryRule) -> Result<(), ComplianceError> {
        // Simplified enforcement actions
        // In production would implement actual enforcement based on rule severity and type
        
        match rule.severity {
            ViolationSeverity::Critical => {
                // Critical violations might trigger system shutdowns or immediate alerts
                env.storage().instance().set(&Symbol::short("critical_enforcement"), &violation_id);
            }
            ViolationSeverity::High => {
                // High violations might restrict access or require immediate action
                env.storage().instance().set(&Symbol::short("high_enforcement"), &violation_id);
            }
            ViolationSeverity::Medium => {
                // Medium violations might generate warnings or require manual review
                env.storage().instance().set(&Symbol::short("medium_enforcement"), &violation_id);
            }
            ViolationSeverity::Low => {
                // Low violations might just be logged
                env.storage().instance().set(&Symbol::short("low_enforcement"), &violation_id);
            }
        }

        Ok(())
    }

    fn collect_compliance_data(env: Env, period_start: u64, period_end: u64) -> (u64, u64, u64, Vec<u64>) {
        let rule_counter: u64 = env.storage().instance()
            .get(&Symbol::short("rule_counter"))
            .unwrap_or(0u64);
        
        let mut violations = Vec::new(&env);
        let violation_counter: u64 = env.storage().instance()
            .get(&Symbol::short("violation_counter"))
            .unwrap_or(0u64);

        // Collect violations within the period (simplified)
        for violation_id in 1..=violation_counter {
            let violation_key = Symbol::short(&format!("violation_{}", violation_id));
            if let Some(violation): ViolationAlert = env.storage().instance().get(&violation_key) {
                if violation.detected_at >= period_start && violation.detected_at <= period_end {
                    violations.push_back(violation_id);
                }
            }
        }

        let non_compliant_rules = violations.len() as u64;
        let compliant_rules = rule_counter - non_compliant_rules;

        (rule_counter, compliant_rules, non_compliant_rules, violations)
    }

    fn hash_evidence(env: Env, evidence: &str) -> BytesN<32> {
        // Simplified hashing - in production would use proper cryptographic hash
        let mut hash_bytes = [0u8; 32];
        let evidence_bytes = evidence.as_bytes();
        
        for i in 0..32.min(evidence_bytes.len()) {
            hash_bytes[i] = evidence_bytes[i] as u8;
        }
        
        BytesN::from_array(&hash_bytes)
    }

    fn log_audit_trail(env: Env, action: String, actor: Address, component: String, details: String, compliance_impact: bool, related_rule_id: Option<u64>) {
        let audit_counter: u64 = env.storage().instance()
            .get(&Symbol::short("audit_counter"))
            .unwrap_or(0u64);
        let new_audit_id = audit_counter + 1;

        let audit_entry = AuditTrailEntry {
            id: new_audit_id,
            action,
            actor,
            component,
            details,
            timestamp: env.ledger().timestamp(),
            compliance_impact,
            related_rule_id,
        };

        let audit_key = Symbol::short(&format!("audit_{}", new_audit_id));
        env.storage().instance().set(&audit_key, &audit_entry);
        env.storage().instance().set(&Symbol::short("audit_counter"), &new_audit_id);
    }
}
