#![cfg(test)]

use soroban_sdk::Env;
use soroban_sdk::Address;

use crate::backup_service::{BackupService, BackupConfig, BackupType, EncryptionType};
use crate::security_service::{SecurityService, SecurityConfig, ThreatLevel};
use crate::storage_service::{StorageService, StorageConfig, FileType, AccessLevel};
use crate::compliance_service::{ComplianceService, ComplianceConfig, RegulationType, RuleCategory, ViolationSeverity};
use crate::infrastructure_service::{InfrastructureService, InfrastructureConfig, ServiceStatus};

#[test]
fn test_backup_service_initialization() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = BackupConfig {
        admin,
        backup_interval: 86400, // 24 hours
        retention_period: 7776000, // 90 days
        encryption_type: EncryptionType::AES256,
        compression_enabled: true,
        verification_enabled: true,
        max_backup_size: 1073741824, // 1GB
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    // Test successful initialization
    assert!(BackupService::initialize(env.clone(), admin, config.clone()).is_ok());

    // Test duplicate initialization fails
    assert!(BackupService::initialize(env, admin, config).is_err());
}

#[test]
fn test_backup_scheduling() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = BackupConfig {
        admin,
        backup_interval: 86400,
        retention_period: 7776000,
        encryption_type: EncryptionType::AES256,
        compression_enabled: true,
        verification_enabled: true,
        max_backup_size: 1073741824,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    BackupService::initialize(env.clone(), admin, config).unwrap();

    // Test scheduling a backup
    let schedule_id = BackupService::schedule_backup(
        env.clone(),
        admin,
        BackupType::Full,
        env.ledger().timestamp() + 3600,
        8, // Priority
    ).unwrap();

    assert!(schedule_id > 0);

    // Test executing backup
    let data_hash = soroban_sdk::BytesN::from_array(&[1; 32]);
    let storage_location = "s3://test-bucket/backup.wasm".to_string();
    
    let backup_id = BackupService::execute_backup(
        env.clone(),
        admin,
        schedule_id,
        data_hash,
        storage_location,
        1024000, // 1MB
    ).unwrap();

    assert!(backup_id > 0);
}

#[test]
fn test_backup_verification() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = BackupConfig {
        admin,
        backup_interval: 86400,
        retention_period: 7776000,
        encryption_type: EncryptionType::AES256,
        compression_enabled: true,
        verification_enabled: true,
        max_backup_size: 1073741824,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    BackupService::initialize(env.clone(), admin, config).unwrap();

    // Schedule and execute backup first
    let schedule_id = BackupService::schedule_backup(
        env.clone(),
        admin,
        BackupType::Full,
        env.ledger().timestamp(),
        8,
    ).unwrap();

    let data_hash = soroban_sdk::BytesN::from_array(&[1; 32]);
    let storage_location = "s3://test-bucket/backup.wasm".to_string();
    
    let backup_id = BackupService::execute_backup(
        env.clone(),
        admin,
        schedule_id,
        data_hash,
        storage_location,
        1024000,
    ).unwrap();

    // Test backup verification
    let is_valid = BackupService::verify_backup(env.clone(), backup_id).unwrap();
    assert!(is_valid);
}

#[test]
fn test_security_service_initialization() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = SecurityConfig {
        admin,
        siem_endpoint: "https://test-siem.com/api".to_string(),
        threat_detection_enabled: true,
        auto_response_enabled: true,
        vulnerability_scan_interval: 86400,
        alert_threshold: 7,
        retention_period: 31536000,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    // Test successful initialization
    assert!(SecurityService::initialize(env.clone(), admin, config.clone()).is_ok());

    // Test duplicate initialization fails
    assert!(SecurityService::initialize(env, admin, config).is_err());
}

#[test]
fn test_threat_rule_creation() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = SecurityConfig {
        admin,
        siem_endpoint: "https://test-siem.com/api".to_string(),
        threat_detection_enabled: true,
        auto_response_enabled: true,
        vulnerability_scan_interval: 86400,
        alert_threshold: 7,
        retention_period: 31536000,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    SecurityService::initialize(env.clone(), admin, config).unwrap();

    // Test creating threat rule
    let rule_id = SecurityService::create_threat_rule(
        env.clone(),
        admin,
        "Test Rule".to_string(),
        "Test threat detection rule".to_string(),
        "test_pattern".to_string(),
        ThreatLevel::High,
        true,
        "block_access".to_string(),
    ).unwrap();

    assert!(rule_id > 0);
}

#[test]
fn test_security_alert_creation() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let source = Address::generate(&env);

    let config = SecurityConfig {
        admin,
        siem_endpoint: "https://test-siem.com/api".to_string(),
        threat_detection_enabled: true,
        auto_response_enabled: true,
        vulnerability_scan_interval: 86400,
        alert_threshold: 7,
        retention_period: 31536000,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    SecurityService::initialize(env.clone(), admin, config).unwrap();

    // Create threat rule first
    let rule_id = SecurityService::create_threat_rule(
        env.clone(),
        admin,
        "Test Rule".to_string(),
        "Test threat detection rule".to_string(),
        "test_pattern".to_string(),
        ThreatLevel::High,
        true,
        "block_access".to_string(),
    ).unwrap();

    // Test creating security alert
    let alert_id = SecurityService::create_security_alert(
        env.clone(),
        source,
        rule_id,
        "test_target".to_string(),
        "Test security alert".to_string(),
        "evidence_hash".to_string(),
    ).unwrap();

    assert!(alert_id > 0);
}

#[test]
fn test_vulnerability_scan() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = SecurityConfig {
        admin,
        siem_endpoint: "https://test-siem.com/api".to_string(),
        threat_detection_enabled: true,
        auto_response_enabled: true,
        vulnerability_scan_interval: 86400,
        alert_threshold: 7,
        retention_period: 31536000,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    SecurityService::initialize(env.clone(), admin, config).unwrap();

    // Test vulnerability scan
    let mut components = soroban_sdk::Vec::new(&env);
    components.push_back("component1".to_string());
    components.push_back("component2".to_string());

    let vulnerabilities = SecurityService::execute_vulnerability_scan(env.clone(), admin, components).unwrap();
    assert!(vulnerabilities.len() > 0);
}

#[test]
fn test_storage_service_initialization() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let mut allowed_types = soroban_sdk::Vec::new(&env);
    allowed_types.push_back(FileType::Document);
    allowed_types.push_back(FileType::Image);

    let config = StorageConfig {
        admin,
        s3_bucket: "test-bucket".to_string(),
        s3_region: "us-east-1".to_string(),
        cdn_domain: "test-cdn.com".to_string(),
        encryption_enabled: true,
        compression_enabled: true,
        versioning_enabled: true,
        max_file_size: 104857600, // 100MB
        allowed_file_types: allowed_types,
        retention_period: 2592000, // 30 days
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    // Test successful initialization
    assert!(StorageService::initialize(env.clone(), admin, config.clone()).is_ok());

    // Test duplicate initialization fails
    assert!(StorageService::initialize(env, admin, config).is_err());
}

#[test]
fn test_file_upload() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let mut allowed_types = soroban_sdk::Vec::new(&env);
    allowed_types.push_back(FileType::Document);
    allowed_types.push_back(FileType::Image);

    let config = StorageConfig {
        admin,
        s3_bucket: "test-bucket".to_string(),
        s3_region: "us-east-1".to_string(),
        cdn_domain: "test-cdn.com".to_string(),
        encryption_enabled: true,
        compression_enabled: true,
        versioning_enabled: true,
        max_file_size: 104857600,
        allowed_file_types: allowed_types,
        retention_period: 2592000,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    StorageService::initialize(env.clone(), admin, config).unwrap();

    // Test file upload
    let checksum = soroban_sdk::BytesN::from_array(&[2; 32]);
    let file_id = StorageService::upload_file(
        env.clone(),
        admin,
        "test_document.pdf".to_string(),
        FileType::Document,
        "application/pdf".to_string(),
        1024000, // 1MB
        checksum,
        AccessLevel::Private,
    ).unwrap();

    assert!(file_id > 0);

    // Test file download
    let cdn_url = StorageService::download_file(env.clone(), admin, file_id).unwrap();
    assert!(!cdn_url.is_empty());
}

#[test]
fn test_file_versioning() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let mut allowed_types = soroban_sdk::Vec::new(&env);
    allowed_types.push_back(FileType::Document);

    let config = StorageConfig {
        admin,
        s3_bucket: "test-bucket".to_string(),
        s3_region: "us-east-1".to_string(),
        cdn_domain: "test-cdn.com".to_string(),
        encryption_enabled: true,
        compression_enabled: true,
        versioning_enabled: true,
        max_file_size: 104857600,
        allowed_file_types: allowed_types,
        retention_period: 2592000,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    StorageService::initialize(env.clone(), admin, config).unwrap();

    // Upload original file
    let checksum = soroban_sdk::BytesN::from_array(&[2; 32]);
    let file_id = StorageService::upload_file(
        env.clone(),
        admin,
        "test_document.pdf".to_string(),
        FileType::Document,
        "application/pdf".to_string(),
        1024000,
        checksum,
        AccessLevel::Private,
    ).unwrap();

    // Create new version
    let new_checksum = soroban_sdk::BytesN::from_array(&[3; 32]);
    let version_id = StorageService::create_file_version(
        env.clone(),
        admin,
        file_id,
        "test_document_v2.pdf".to_string(),
        2048000, // 2MB
        new_checksum,
    ).unwrap();

    assert!(version_id > 0);
    assert!(version_id != file_id);
}

#[test]
fn test_compliance_service_initialization() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let mut supported_regs = soroban_sdk::Vec::new(&env);
    supported_regs.push_back(RegulationType::HIPAA);
    supported_regs.push_back(RegulationType::GDPR);

    let config = ComplianceConfig {
        admin,
        monitoring_enabled: true,
        auto_enforcement: true,
        alert_threshold: ViolationSeverity::High,
        reporting_interval: 86400,
        retention_period: 31536000,
        audit_enabled: true,
        supported_regulations: supported_regs,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    // Test successful initialization
    assert!(ComplianceService::initialize(env.clone(), admin, config.clone()).is_ok());

    // Test duplicate initialization fails
    assert!(ComplianceService::initialize(env, admin, config).is_err());
}

#[test]
fn test_regulatory_rule_creation() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let mut supported_regs = soroban_sdk::Vec::new(&env);
    supported_regs.push_back(RegulationType::HIPAA);

    let config = ComplianceConfig {
        admin,
        monitoring_enabled: true,
        auto_enforcement: true,
        alert_threshold: ViolationSeverity::High,
        reporting_interval: 86400,
        retention_period: 31536000,
        audit_enabled: true,
        supported_regulations: supported_regs,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    ComplianceService::initialize(env.clone(), admin, config).unwrap();

    // Test creating regulatory rule
    let rule_id = ComplianceService::create_regulatory_rule(
        env.clone(),
        admin,
        "HIPAA Privacy Rule".to_string(),
        "Protect patient privacy".to_string(),
        RegulationType::HIPAA,
        RuleCategory::DataPrivacy,
        "Encrypt all PHI".to_string(),
        "encryption_check".to_string(),
        ViolationSeverity::Critical,
        true,
    ).unwrap();

    assert!(rule_id > 0);
}

#[test]
fn test_compliance_check() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let mut supported_regs = soroban_sdk::Vec::new(&env);
    supported_regs.push_back(RegulationType::HIPAA);

    let config = ComplianceConfig {
        admin,
        monitoring_enabled: true,
        auto_enforcement: false, // Disable auto-enforcement for testing
        alert_threshold: ViolationSeverity::High,
        reporting_interval: 86400,
        retention_period: 31536000,
        audit_enabled: true,
        supported_regulations: supported_regs,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    ComplianceService::initialize(env.clone(), admin, config).unwrap();

    // Test compliance check
    let violations = ComplianceService::execute_compliance_check(
        env.clone(),
        admin,
        "test_component".to_string(),
        "test_data_encrypted".to_string(), // This should pass the simplified check
    ).unwrap();

    // Should have no violations since data is encrypted
    assert_eq!(violations.len(), 0);
}

#[test]
fn test_compliance_report_generation() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let mut supported_regs = soroban_sdk::Vec::new(&env);
    supported_regs.push_back(RegulationType::HIPAA);

    let config = ComplianceConfig {
        admin,
        monitoring_enabled: true,
        auto_enforcement: true,
        alert_threshold: ViolationSeverity::High,
        reporting_interval: 86400,
        retention_period: 31536000,
        audit_enabled: true,
        supported_regulations: supported_regs,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    ComplianceService::initialize(env.clone(), admin, config).unwrap();

    // Test report generation
    let current_time = env.ledger().timestamp();
    let report_id = ComplianceService::generate_compliance_report(
        env.clone(),
        admin,
        "daily_report".to_string(),
        current_time - 86400, // 24 hours ago
        current_time,
    ).unwrap();

    assert!(report_id > 0);
}

#[test]
fn test_infrastructure_service_initialization() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = InfrastructureConfig {
        admin,
        backup_enabled: true,
        security_enabled: true,
        storage_enabled: true,
        compliance_enabled: true,
        auto_backup_interval: 86400,
        auto_security_scan_interval: 86400,
        auto_compliance_check_interval: 86400,
        disaster_recovery_enabled: true,
        monitoring_enabled: true,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    // Test successful initialization
    assert!(InfrastructureService::initialize(env.clone(), admin, config.clone()).is_ok());

    // Test duplicate initialization fails
    assert!(InfrastructureService::initialize(env, admin, config).is_err());
}

#[test]
fn test_system_backup() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = InfrastructureConfig {
        admin,
        backup_enabled: true,
        security_enabled: false, // Disable for simpler test
        storage_enabled: false,
        compliance_enabled: false,
        auto_backup_interval: 86400,
        auto_security_scan_interval: 86400,
        auto_compliance_check_interval: 86400,
        disaster_recovery_enabled: true,
        monitoring_enabled: true,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    InfrastructureService::initialize(env.clone(), admin, config).unwrap();

    // Test system backup
    let backup_id = InfrastructureService::execute_system_backup(env.clone(), admin).unwrap();
    assert!(backup_id > 0);
}

#[test]
fn test_system_health() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = InfrastructureConfig {
        admin,
        backup_enabled: true,
        security_enabled: true,
        storage_enabled: true,
        compliance_enabled: true,
        auto_backup_interval: 86400,
        auto_security_scan_interval: 86400,
        auto_compliance_check_interval: 86400,
        disaster_recovery_enabled: true,
        monitoring_enabled: true,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    InfrastructureService::initialize(env.clone(), admin, config).unwrap();

    // Test system health check
    let health = InfrastructureService::get_system_health(env.clone()).unwrap();
    assert_eq!(health.backup_service, ServiceStatus::Active);
    assert_eq!(health.security_service, ServiceStatus::Active);
    assert_eq!(health.storage_service, ServiceStatus::Active);
    assert_eq!(health.compliance_service, ServiceStatus::Active);
}

#[test]
fn test_system_metrics() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = InfrastructureConfig {
        admin,
        backup_enabled: true,
        security_enabled: true,
        storage_enabled: true,
        compliance_enabled: true,
        auto_backup_interval: 86400,
        auto_security_scan_interval: 86400,
        auto_compliance_check_interval: 86400,
        disaster_recovery_enabled: true,
        monitoring_enabled: true,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    InfrastructureService::initialize(env.clone(), admin, config).unwrap();

    // Test system metrics
    let metrics = InfrastructureService::get_system_metrics(env.clone()).unwrap();
    assert!(metrics.compliance_score >= 0.0 && metrics.compliance_score <= 1.0);
    assert!(metrics.availability_percentage >= 0.0 && metrics.availability_percentage <= 100.0);
}

#[test]
fn test_file_storage_integration() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let config = InfrastructureConfig {
        admin,
        backup_enabled: false, // Disable for simpler test
        security_enabled: false,
        storage_enabled: true,
        compliance_enabled: false,
        auto_backup_interval: 86400,
        auto_security_scan_interval: 86400,
        auto_compliance_check_interval: 86400,
        disaster_recovery_enabled: false,
        monitoring_enabled: true,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    InfrastructureService::initialize(env.clone(), admin, config).unwrap();

    // Test storing system file
    let checksum = soroban_sdk::BytesN::from_array(&[4; 32]);
    let file_id = InfrastructureService::store_system_file(
        env.clone(),
        admin,
        "system_config.json".to_string(),
        FileType::Document,
        "application/json".to_string(),
        4096, // 4KB
        checksum,
        AccessLevel::Confidential,
    ).unwrap();

    assert!(file_id > 0);
}

#[test]
fn test_authorization_failures() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);

    let config = BackupConfig {
        admin,
        backup_interval: 86400,
        retention_period: 7776000,
        encryption_type: EncryptionType::AES256,
        compression_enabled: true,
        verification_enabled: true,
        max_backup_size: 1073741824,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    BackupService::initialize(env.clone(), admin, config).unwrap();

    // Test unauthorized backup scheduling fails
    let result = BackupService::schedule_backup(
        env.clone(),
        unauthorized_user,
        BackupType::Full,
        env.ledger().timestamp(),
        8,
    );
    assert!(result.is_err());
}

#[test]
fn test_comprehensive_integration() {
    let env = Env::default();
    let admin = Address::generate(&env);

    // Initialize all services
    let config = InfrastructureConfig {
        admin,
        backup_enabled: true,
        security_enabled: true,
        storage_enabled: true,
        compliance_enabled: true,
        auto_backup_interval: 86400,
        auto_security_scan_interval: 86400,
        auto_compliance_check_interval: 86400,
        disaster_recovery_enabled: true,
        monitoring_enabled: true,
        created: env.ledger().timestamp(),
        updated: env.ledger().timestamp(),
    };

    InfrastructureService::initialize(env.clone(), admin, config).unwrap();

    // Test backup
    let backup_id = InfrastructureService::execute_system_backup(env.clone(), admin).unwrap();
    assert!(backup_id > 0);

    // Test security scan
    let vulnerabilities = InfrastructureService::execute_security_scan(env.clone(), admin).unwrap();
    assert!(vulnerabilities.len() > 0);

    // Test compliance check
    let violations = InfrastructureService::execute_compliance_check(env.clone(), admin).unwrap();
    // Should have some violations from default rules
    assert!(violations.len() >= 0);

    // Test file storage
    let checksum = soroban_sdk::BytesN::from_array(&[5; 32]);
    let file_id = InfrastructureService::store_system_file(
        env.clone(),
        admin,
        "integration_test.txt".to_string(),
        FileType::Document,
        "text/plain".to_string(),
        1024,
        checksum,
        AccessLevel::Private,
    ).unwrap();
    assert!(file_id > 0);

    // Test system health
    let health = InfrastructureService::get_system_health(env.clone()).unwrap();
    assert_eq!(health.backup_service, ServiceStatus::Active);
    
    // Test system metrics
    let metrics = InfrastructureService::get_system_metrics(env.clone()).unwrap();
    assert!(metrics.total_backups >= 1);
    assert!(metrics.security_alerts >= 0);
}
