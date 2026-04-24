#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec, Map,
    BytesN, String
};

use crate::backup_service::{BackupService, BackupConfig, BackupType};
use crate::security_service::{SecurityService, SecurityConfig, ThreatLevel};
use crate::storage_service::{StorageService, StorageConfig, FileType, AccessLevel};
use crate::compliance_service::{ComplianceService, ComplianceConfig, ComplianceStatus};

// ========== CONSTANTS ==========
const INFRASTRUCTURE_SERVICE: Symbol = Symbol::short("IS");
const INFRASTRUCTURE_CONFIG: Symbol = Symbol::short("IC");
const SERVICE_STATUS: Symbol = Symbol::short("SS");
const SYSTEM_HEALTH: Symbol = Symbol::short("SH");

// ========== TYPES ==========
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum ServiceStatus {
    Active = 0,
    Inactive = 1,
    Maintenance = 2,
    Error = 3,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InfrastructureConfig {
    pub admin: Address,
    pub backup_enabled: bool,
    pub security_enabled: bool,
    pub storage_enabled: bool,
    pub compliance_enabled: bool,
    pub auto_backup_interval: u64, // in seconds
    pub auto_security_scan_interval: u64, // in seconds
    pub auto_compliance_check_interval: u64, // in seconds
    pub disaster_recovery_enabled: bool,
    pub monitoring_enabled: bool,
    pub created: u64,
    pub updated: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServiceHealth {
    pub backup_service: ServiceStatus,
    pub security_service: ServiceStatus,
    pub storage_service: ServiceStatus,
    pub compliance_service: ServiceStatus,
    pub last_health_check: u64,
    pub uptime_percentage: f32,
    pub error_count: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemMetrics {
    pub total_storage_used: u64,
    pub total_backups: u64,
    pub security_alerts: u64,
    pub compliance_score: f32,
    pub active_incidents: u64,
    pub system_load: f32,
    pub response_time: u64, // in milliseconds
    pub availability_percentage: f32,
}

// ========== ERRORS ==========
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum InfrastructureError {
    NotAuthorized = 1,
    InvalidConfig = 2,
    ServiceNotAvailable = 3,
    IntegrationFailed = 4,
    SystemError = 5,
    ServiceDisabled = 6,
}

// ========== CONTRACT ==========
#[contract]
pub struct InfrastructureService;

#[contractimpl]
impl InfrastructureService {
    // Initialize infrastructure service
    pub fn initialize(env: Env, admin: Address, config: InfrastructureConfig) -> Result<(), InfrastructureError> {
        // Check if already initialized
        if env.storage().instance().has(&INFRASTRUCTURE_SERVICE) {
            return Err(InfrastructureError::InvalidConfig);
        }

        // Verify admin is authorized
        admin.require_auth();

        // Store configuration
        env.storage().instance().set(&INFRASTRUCTURE_CONFIG, &config);

        // Initialize individual services if enabled
        if config.backup_enabled {
            let backup_config = BackupConfig {
                admin,
                backup_interval: config.auto_backup_interval,
                retention_period: 7776000, // 90 days
                encryption_type: crate::backup_service::EncryptionType::AES256,
                compression_enabled: true,
                verification_enabled: true,
                max_backup_size: 1073741824, // 1GB
                created: env.ledger().timestamp(),
                updated: env.ledger().timestamp(),
            };
            BackupService::initialize(env.clone(), admin, backup_config)
                .map_err(|_| InfrastructureError::IntegrationFailed)?;
        }

        if config.security_enabled {
            let security_config = SecurityConfig {
                admin,
                siem_endpoint: "https://siem.healthcare.com/api".to_string(),
                threat_detection_enabled: true,
                auto_response_enabled: true,
                vulnerability_scan_interval: config.auto_security_scan_interval,
                alert_threshold: 7,
                retention_period: 31536000, // 1 year
                created: env.ledger().timestamp(),
                updated: env.ledger().timestamp(),
            };
            SecurityService::initialize(env.clone(), admin, security_config)
                .map_err(|_| InfrastructureError::IntegrationFailed)?;
        }

        if config.storage_enabled {
            let mut allowed_types = Vec::new(&env);
            allowed_types.push_back(FileType::Image);
            allowed_types.push_back(FileType::Document);
            allowed_types.push_back(FileType::MedicalRecord);

            let storage_config = StorageConfig {
                admin,
                s3_bucket: "healthcare-drips-storage".to_string(),
                s3_region: "us-east-1".to_string(),
                cdn_domain: "cdn.healthcare.com".to_string(),
                encryption_enabled: true,
                compression_enabled: true,
                versioning_enabled: true,
                max_file_size: 104857600, // 100MB
                allowed_file_types: allowed_types,
                retention_period: 2592000, // 30 days
                created: env.ledger().timestamp(),
                updated: env.ledger().timestamp(),
            };
            StorageService::initialize(env.clone(), admin, storage_config)
                .map_err(|_| InfrastructureError::IntegrationFailed)?;
        }

        if config.compliance_enabled {
            let mut supported_regs = Vec::new(&env);
            supported_regs.push_back(crate::compliance_service::RegulationType::HIPAA);
            supported_regs.push_back(crate::compliance_service::RegulationType::GDPR);

            let compliance_config = ComplianceConfig {
                admin,
                monitoring_enabled: true,
                auto_enforcement: true,
                alert_threshold: crate::compliance_service::ViolationSeverity::High,
                reporting_interval: config.auto_compliance_check_interval,
                retention_period: 31536000, // 1 year
                audit_enabled: true,
                supported_regulations: supported_regs,
                created: env.ledger().timestamp(),
                updated: env.ledger().timestamp(),
            };
            ComplianceService::initialize(env.clone(), admin, compliance_config)
                .map_err(|_| InfrastructureError::IntegrationFailed)?;
        }

        // Initialize service health tracking
        let service_health = ServiceHealth {
            backup_service: if config.backup_enabled { ServiceStatus::Active } else { ServiceStatus::Inactive },
            security_service: if config.security_enabled { ServiceStatus::Active } else { ServiceStatus::Inactive },
            storage_service: if config.storage_enabled { ServiceStatus::Active } else { ServiceStatus::Inactive },
            compliance_service: if config.compliance_enabled { ServiceStatus::Active } else { ServiceStatus::Inactive },
            last_health_check: env.ledger().timestamp(),
            uptime_percentage: 100.0,
            error_count: 0,
        };
        env.storage().instance().set(&SERVICE_STATUS, &service_health);

        // Mark as initialized
        env.storage().instance().set(&INFRASTRUCTURE_SERVICE, &true);

        Ok(())
    }

    // Execute comprehensive system backup
    pub fn execute_system_backup(env: Env, admin: Address) -> Result<u64, BackupType> {
        // Get infrastructure config
        let config: InfrastructureConfig = env.storage().instance()
            .get(&INFRASTRUCTURE_CONFIG)
            .ok_or(InfrastructureError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(InfrastructureError::NotAuthorized);
        }

        admin.require_auth();

        // Check if backup service is enabled
        if !config.backup_enabled {
            return Err(InfrastructureError::ServiceDisabled);
        }

        // Schedule full system backup
        let backup_id = BackupService::schedule_backup(
            env.clone(),
            admin,
            BackupType::Full,
            env.ledger().timestamp(),
            10, // Highest priority
        ).map_err(|_| InfrastructureError::IntegrationFailed)?;

        // Simulate backup execution with system data
        let system_data_hash = BytesN::from_array(&[1; 32]); // Simplified system data hash
        let storage_location = format!("s3://system-backups/backup_{}", backup_id);

        let completed_backup_id = BackupService::execute_backup(
            env.clone(),
            admin,
            backup_id,
            system_data_hash,
            storage_location,
            1024000, // 1MB backup size
        ).map_err(|_| InfrastructureError::IntegrationFailed)?;

        // Log backup in security service
        if config.security_enabled {
            let _ = SecurityService::create_security_alert(
                env.clone(),
                admin,
                1, // System backup rule ID
                "system".to_string(),
                "System backup completed".to_string(),
                format!("Backup ID: {}", completed_backup_id),
            );
        }

        Ok(completed_backup_id)
    }

    // Execute comprehensive security scan
    pub fn execute_security_scan(env: Env, admin: Address) -> Result<Vec<u64>, InfrastructureError> {
        // Get infrastructure config
        let config: InfrastructureConfig = env.storage().instance()
            .get(&INFRASTRUCTURE_CONFIG)
            .ok_or(InfrastructureError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(InfrastructureError::NotAuthorized);
        }

        admin.require_auth();

        // Check if security service is enabled
        if !config.security_enabled {
            return Err(InfrastructureError::ServiceDisabled);
        }

        // Define system components to scan
        let mut components = Vec::new(&env);
        components.push_back("backup_service".to_string());
        components.push_back("storage_service".to_string());
        components.push_back("compliance_service".to_string());
        components.push_back("smart_contracts".to_string());

        // Execute vulnerability scan
        let vulnerabilities = SecurityService::execute_vulnerability_scan(env.clone(), admin, components)
            .map_err(|_| InfrastructureError::IntegrationFailed)?;

        Ok(vulnerabilities)
    }

    // Execute compliance check
    pub fn execute_compliance_check(env: Env, admin: Address) -> Result<Vec<u64>, InfrastructureError> {
        // Get infrastructure config
        let config: InfrastructureConfig = env.storage().instance()
            .get(&INFRASTRUCTURE_CONFIG)
            .ok_or(InfrastructureError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(InfrastructureError::NotAuthorized);
        }

        admin.require_auth();

        // Check if compliance service is enabled
        if !config.compliance_enabled {
            return Err(InfrastructureError::ServiceDisabled);
        }

        // Execute compliance check for all services
        let violations = ComplianceService::execute_compliance_check(
            env.clone(),
            admin,
            "infrastructure_services".to_string(),
            "comprehensive_system_check".to_string(),
        ).map_err(|_| InfrastructureError::IntegrationFailed)?;

        Ok(violations)
    }

    // Store system file with automatic backup
    pub fn store_system_file(
        env: Env,
        owner: Address,
        name: String,
        file_type: FileType,
        mime_type: String,
        size: u64,
        checksum: BytesN<32>,
        access_level: AccessLevel,
    ) -> Result<u64, InfrastructureError> {
        // Get infrastructure config
        let config: InfrastructureConfig = env.storage().instance()
            .get(&INFRASTRUCTURE_CONFIG)
            .ok_or(InfrastructureError::InvalidConfig)?;

        // Check if storage service is enabled
        if !config.storage_enabled {
            return Err(InfrastructureError::ServiceDisabled);
        }

        // Upload file
        let file_id = StorageService::upload_file(
            env.clone(),
            owner,
            name,
            file_type,
            mime_type,
            size,
            checksum,
            access_level,
        ).map_err(|_| InfrastructureError::IntegrationFailed)?;

        // If this is a critical file, create backup
        if access_level == AccessLevel::Confidential && config.backup_enabled {
            let _ = Self::execute_system_backup(env.clone(), config.admin);
        }

        // Log file access in security service
        if config.security_enabled {
            let _ = SecurityService::create_security_alert(
                env.clone(),
                owner,
                2, // File access rule ID
                format!("file_{}", file_id),
                "System file uploaded".to_string(),
                format!("File ID: {}, Size: {}", file_id, size),
            );
        }

        Ok(file_id)
    }

    // Get comprehensive system health
    pub fn get_system_health(env: Env) -> Result<ServiceHealth, InfrastructureError> {
        // Verify service is initialized
        if !env.storage().instance().has(&INFRASTRUCTURE_SERVICE) {
            return Err(InfrastructureError::InvalidConfig);
        }

        let mut service_health: ServiceHealth = env.storage().instance()
            .get(&SERVICE_STATUS)
            .unwrap_or(ServiceHealth {
                backup_service: ServiceStatus::Inactive,
                security_service: ServiceStatus::Inactive,
                storage_service: ServiceStatus::Inactive,
                compliance_service: ServiceStatus::Inactive,
                last_health_check: 0,
                uptime_percentage: 0.0,
                error_count: 0,
            });

        // Update health check timestamp
        service_health.last_health_check = env.ledger().timestamp();
        
        // Calculate uptime (simplified - would track actual uptime)
        service_health.uptime_percentage = 99.9;

        env.storage().instance().set(&SERVICE_STATUS, &service_health);

        Ok(service_health)
    }

    // Get comprehensive system metrics
    pub fn get_system_metrics(env: Env) -> Result<SystemMetrics, InfrastructureError> {
        // Verify service is initialized
        if !env.storage().instance().has(&INFRASTRUCTURE_SERVICE) {
            return Err(InfrastructureError::InvalidConfig);
        }

        let config: InfrastructureConfig = env.storage().instance()
            .get(&INFRASTRUCTURE_CONFIG)
            .unwrap();

        let mut total_storage_used = 0u64;
        let mut total_backups = 0u64;
        let mut security_alerts = 0u64;
        let mut compliance_score = 1.0;
        let mut active_incidents = 0u64;

        // Collect metrics from enabled services
        if config.storage_enabled {
            if let Ok(analytics) = StorageService::get_storage_analytics(env.clone()) {
                total_storage_used = analytics.total_storage_used;
            }
        }

        if config.backup_enabled {
            if let Ok(analytics) = BackupService::get_backup_analytics(env.clone()) {
                total_backups = analytics.get(Symbol::short("total_backups")).unwrap_or(0);
            }
        }

        if config.security_enabled {
            if let Ok(metrics) = SecurityService::get_security_metrics(env.clone()) {
                security_alerts = metrics.total_alerts;
                active_incidents = metrics.active_incidents;
            }
        }

        if config.compliance_enabled {
            if let Ok(metrics) = ComplianceService::get_compliance_metrics(env.clone()) {
                compliance_score = metrics.compliance_score;
            }
        }

        let system_metrics = SystemMetrics {
            total_storage_used,
            total_backups,
            security_alerts,
            compliance_score,
            active_incidents,
            system_load: 0.65, // Simplified system load
            response_time: 150, // 150ms average response time
            availability_percentage: 99.9,
        };

        Ok(system_metrics)
    }

    // Update infrastructure configuration
    pub fn update_config(env: Env, admin: Address, config: InfrastructureConfig) -> Result<(), InfrastructureError> {
        // Get current config to verify admin
        let current_config: InfrastructureConfig = env.storage().instance()
            .get(&INFRASTRUCTURE_CONFIG)
            .ok_or(InfrastructureError::InvalidConfig)?;

        // Verify admin authorization
        if admin != current_config.admin {
            return Err(InfrastructureError::NotAuthorized);
        }

        admin.require_auth();

        // Update configuration
        env.storage().instance().set(&INFRASTRUCTURE_CONFIG, &config);

        Ok(())
    }

    // Execute disaster recovery
    pub fn execute_disaster_recovery(env: Env, admin: Address, restore_point_id: u64) -> Result<Vec<String>, InfrastructureError> {
        // Get infrastructure config
        let config: InfrastructureConfig = env.storage().instance()
            .get(&INFRASTRUCTURE_CONFIG)
            .ok_or(InfrastructureError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(InfrastructureError::NotAuthorized);
        }

        admin.require_auth();

        // Check if disaster recovery is enabled
        if !config.disaster_recovery_enabled {
            return Err(InfrastructureError::ServiceDisabled);
        }

        // Check if backup service is available
        if !config.backup_enabled {
            return Err(InfrastructureError::ServiceNotAvailable);
        }

        // Execute restore from backup
        let storage_locations = BackupService::restore_from_point(env.clone(), admin, restore_point_id)
            .map_err(|_| InfrastructureError::IntegrationFailed)?;

        // Log disaster recovery in security service
        if config.security_enabled {
            let _ = SecurityService::create_security_alert(
                env.clone(),
                admin,
                3, // Disaster recovery rule ID
                "system".to_string(),
                "Disaster recovery initiated".to_string(),
                format!("Restore point ID: {}", restore_point_id),
            );
        }

        Ok(storage_locations)
    }
}
