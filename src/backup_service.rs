#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec, Map,
    BytesN, String
};


// ========== CONSTANTS ==========
const BACKUP_SERVICE: Symbol = Symbol::short("BS");
const BACKUP_CONFIG: Symbol = Symbol::short("BC");
const BACKUP_SCHEDULE: Symbol = Symbol::short("BSCH");
const BACKUP_DATA: Symbol = Symbol::short("BD");
const BACKUP_LOG: Symbol = Symbol::short("BL");

// ========== TYPES ==========
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum BackupType {
    Full = 0,
    Incremental = 1,
    Differential = 2,
    TransactionLog = 3,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum BackupStatus {
    Scheduled = 0,
    InProgress = 1,
    Completed = 2,
    Failed = 3,
    Restoring = 4,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum EncryptionType {
    AES256 = 0,
    ChaCha20 = 1,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackupConfig {
    pub admin: Address,
    pub backup_interval: u64, // in seconds
    pub retention_period: u64, // in seconds
    pub encryption_type: EncryptionType,
    pub compression_enabled: bool,
    pub verification_enabled: bool,
    pub max_backup_size: u64, // in bytes
    pub created: u64,
    pub updated: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackupSchedule {
    pub id: u64,
    pub backup_type: BackupType,
    pub scheduled_time: u64,
    pub priority: u8, // 1-10, 10 being highest
    pub retry_count: u8,
    pub max_retries: u8,
    pub status: BackupStatus,
    pub created: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackupData {
    pub id: u64,
    pub schedule_id: u64,
    pub backup_type: BackupType,
    pub data_hash: BytesN<32>,
    pub encrypted_key: BytesN<32>,
    pub storage_location: String, // IPFS hash or S3 location
    pub size: u64,
    pub compression_ratio: f32,
    pub checksum: BytesN<32>,
    pub created: u64,
    pub status: BackupStatus,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackupLog {
    pub id: u64,
    pub backup_id: u64,
    pub action: String, // "created", "verified", "restored", "failed"
    pub details: String,
    pub performer: Address,
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestorePoint {
    pub id: u64,
    pub timestamp: u64,
    pub backup_ids: Vec<u64>,
    pub description: String,
    pub created_by: Address,
    pub is_valid: bool,
}

// ========== ERRORS ==========
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum BackupError {
    NotAuthorized = 1,
    InvalidConfig = 2,
    BackupNotFound = 3,
    RestoreFailed = 4,
    EncryptionFailed = 5,
    VerificationFailed = 6,
    StorageError = 7,
    InvalidBackupType = 8,
    ScheduleConflict = 9,
    SizeLimitExceeded = 10,
}

// ========== CONTRACT ==========
#[contract]
pub struct BackupService;

#[contractimpl]
impl BackupService {
    // Initialize backup service
    pub fn initialize(env: Env, admin: Address, config: BackupConfig) -> Result<(), BackupError> {
        // Check if already initialized
        if env.storage().instance().has(&BACKUP_SERVICE) {
            return Err(BackupError::InvalidConfig);
        }

        // Verify admin is authorized
        admin.require_auth();

        // Store configuration
        env.storage().instance().set(&BACKUP_CONFIG, &config);
        
        // Initialize backup counters
        env.storage().instance().set(&Symbol::short("backup_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("schedule_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("log_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("restore_counter"), &0u64);

        // Mark as initialized
        env.storage().instance().set(&BACKUP_SERVICE, &true);

        Ok(())
    }

    // Update backup configuration
    pub fn update_config(env: Env, admin: Address, config: BackupConfig) -> Result<(), BackupError> {
        // Verify service is initialized
        if !env.storage().instance().has(&BACKUP_SERVICE) {
            return Err(BackupError::InvalidConfig);
        }

        // Get current config to verify admin
        let current_config: BackupConfig = env.storage().instance()
            .get(&BACKUP_CONFIG)
            .unwrap();

        // Verify admin authorization
        if admin != current_config.admin {
            return Err(BackupError::NotAuthorized);
        }

        admin.require_auth();

        // Update configuration
        env.storage().instance().set(&BACKUP_CONFIG, &config);

        Ok(())
    }

    // Schedule a backup
    pub fn schedule_backup(
        env: Env,
        admin: Address,
        backup_type: BackupType,
        scheduled_time: u64,
        priority: u8,
    ) -> Result<u64, BackupError> {
        // Verify service is initialized
        if !env.storage().instance().has(&BACKUP_SERVICE) {
            return Err(BackupError::InvalidConfig);
        }

        // Get config to verify admin
        let config: BackupConfig = env.storage().instance()
            .get(&BACKUP_CONFIG)
            .unwrap();

        // Verify admin authorization
        if admin != config.admin {
            return Err(BackupError::NotAuthorized);
        }

        admin.require_auth();

        // Validate priority
        if priority == 0 || priority > 10 {
            return Err(BackupError::InvalidConfig);
        }

        // Create backup schedule
        let schedule_counter: u64 = env.storage().instance()
            .get(&Symbol::short("schedule_counter"))
            .unwrap();
        let new_schedule_id = schedule_counter + 1;

        let schedule = BackupSchedule {
            id: new_schedule_id,
            backup_type,
            scheduled_time,
            priority,
            retry_count: 0,
            max_retries: 3,
            status: BackupStatus::Scheduled,
            created: env.ledger().timestamp(),
        };

        // Store schedule
        let schedule_key = Symbol::short(&format!("schedule_{}", new_schedule_id));
        env.storage().instance().set(&schedule_key, &schedule);

        // Update counter
        env.storage().instance().set(&Symbol::short("schedule_counter"), &new_schedule_id);

        // Log action
        Self::log_action(
            env,
            0, // No backup ID yet
            "scheduled".to_string(),
            format!("Backup scheduled: type={:?}, time={}", backup_type, scheduled_time),
            admin,
        );

        Ok(new_schedule_id)
    }

    // Execute backup
    pub fn execute_backup(
        env: Env,
        admin: Address,
        schedule_id: u64,
        data_hash: BytesN<32>,
        storage_location: String,
        size: u64,
    ) -> Result<u64, BackupError> {
        // Verify service is initialized
        if !env.storage().instance().has(&BACKUP_SERVICE) {
            return Err(BackupError::InvalidConfig);
        }

        // Get config to verify admin
        let config: BackupConfig = env.storage().instance()
            .get(&BACKUP_CONFIG)
            .unwrap();

        // Verify admin authorization
        if admin != config.admin {
            return Err(BackupError::NotAuthorized);
        }

        admin.require_auth();

        // Get schedule
        let schedule_key = Symbol::short(&format!("schedule_{}", schedule_id));
        let mut schedule: BackupSchedule = env.storage().instance()
            .get(&schedule_key)
            .ok_or(BackupError::BackupNotFound)?;

        // Check if backup can be executed
        if schedule.status != BackupStatus::Scheduled {
            return Err(BackupError::ScheduleConflict);
        }

        // Check size limit
        if size > config.max_backup_size {
            return Err(BackupError::SizeLimitExceeded);
        }

        // Update schedule status
        schedule.status = BackupStatus::InProgress;
        env.storage().instance().set(&schedule_key, &schedule);

        // Generate encryption key (simplified - in production would use proper key derivation)
        let encrypted_key = Self::generate_encryption_key(env, &data_hash);

        // Calculate checksum (simplified - would use proper hash in production)
        let checksum = Self::calculate_checksum(env, &data_hash, size);

        // Create backup data
        let backup_counter: u64 = env.storage().instance()
            .get(&Symbol::short("backup_counter"))
            .unwrap();
        let new_backup_id = backup_counter + 1;

        let backup_data = BackupData {
            id: new_backup_id,
            schedule_id,
            backup_type: schedule.backup_type,
            data_hash,
            encrypted_key,
            storage_location,
            size,
            compression_ratio: 0.8, // Simplified - would calculate actual ratio
            checksum,
            created: env.ledger().timestamp(),
            status: BackupStatus::Completed,
        };

        // Store backup data
        let backup_key = Symbol::short(&format!("backup_{}", new_backup_id));
        env.storage().instance().set(&backup_key, &backup_data);

        // Update schedule status
        schedule.status = BackupStatus::Completed;
        env.storage().instance().set(&schedule_key, &schedule);

        // Update counter
        env.storage().instance().set(&Symbol::short("backup_counter"), &new_backup_id);

        // Verify backup if enabled
        if config.verification_enabled {
            Self::verify_backup(env, new_backup_id)?;
        }

        // Log action
        Self::log_action(
            env,
            new_backup_id,
            "created".to_string(),
            format!("Backup created successfully, size: {} bytes", size),
            admin,
        );

        Ok(new_backup_id)
    }

    // Verify backup integrity
    pub fn verify_backup(env: Env, backup_id: u64) -> Result<bool, BackupError> {
        // Get backup data
        let backup_key = Symbol::short(&format!("backup_{}", backup_id));
        let backup: BackupData = env.storage().instance()
            .get(&backup_key)
            .ok_or(BackupError::BackupNotFound)?;

        // Simplified verification - in production would verify checksum and data integrity
        let is_valid = backup.checksum != BytesN::from_array(&[0; 32]);

        // Update backup status based on verification
        let mut updated_backup = backup;
        updated_backup.status = if is_valid {
            BackupStatus::Completed
        } else {
            BackupStatus::Failed
        };

        env.storage().instance().set(&backup_key, &updated_backup);

        // Log verification
        Self::log_action(
            env,
            backup_id,
            "verified".to_string(),
            format!("Backup verification result: {}", is_valid),
            env.current_contract_address(),
        );

        Ok(is_valid)
    }

    // Create restore point
    pub fn create_restore_point(
        env: Env,
        admin: Address,
        backup_ids: Vec<u64>,
        description: String,
    ) -> Result<u64, BackupError> {
        // Get config to verify admin
        let config: BackupConfig = env.storage().instance()
            .get(&BACKUP_CONFIG)
            .unwrap();

        // Verify admin authorization
        if admin != config.admin {
            return Err(BackupError::NotAuthorized);
        }

        admin.require_auth();

        // Verify all backups exist and are valid
        for backup_id in backup_ids.iter() {
            let backup_key = Symbol::short(&format!("backup_{}", backup_id));
            let backup: BackupData = env.storage().instance()
                .get(&backup_key)
                .ok_or(BackupError::BackupNotFound)?;

            if backup.status != BackupStatus::Completed {
                return Err(BackupError::RestoreFailed);
            }
        }

        // Create restore point
        let restore_counter: u64 = env.storage().instance()
            .get(&Symbol::short("restore_counter"))
            .unwrap();
        let new_restore_id = restore_counter + 1;

        let restore_point = RestorePoint {
            id: new_restore_id,
            timestamp: env.ledger().timestamp(),
            backup_ids: backup_ids.clone(),
            description,
            created_by: admin,
            is_valid: true,
        };

        // Store restore point
        let restore_key = Symbol::short(&format!("restore_{}", new_restore_id));
        env.storage().instance().set(&restore_key, &restore_point);

        // Update counter
        env.storage().instance().set(&Symbol::short("restore_counter"), &new_restore_id);

        // Log action
        Self::log_action(
            env,
            0,
            "restore_point_created".to_string(),
            format!("Restore point created with {} backups", backup_ids.len()),
            admin,
        );

        Ok(new_restore_id)
    }

    // Restore from backup
    pub fn restore_from_point(
        env: Env,
        admin: Address,
        restore_point_id: u64,
    ) -> Result<Vec<String>, BackupError> {
        // Get config to verify admin
        let config: BackupConfig = env.storage().instance()
            .get(&BACKUP_CONFIG)
            .unwrap();

        // Verify admin authorization
        if admin != config.admin {
            return Err(BackupError::NotAuthorized);
        }

        admin.require_auth();

        // Get restore point
        let restore_key = Symbol::short(&format!("restore_{}", restore_point_id));
        let restore_point: RestorePoint = env.storage().instance()
            .get(&restore_key)
            .ok_or(BackupError::BackupNotFound)?;

        if !restore_point.is_valid {
            return Err(BackupError::RestoreFailed);
        }

        // Collect storage locations for restoration
        let mut storage_locations = Vec::new(&env);
        
        for backup_id in restore_point.backup_ids.iter() {
            let backup_key = Symbol::short(&format!("backup_{}", backup_id));
            let backup: BackupData = env.storage().instance()
                .get(&backup_key)
                .ok_or(BackupError::BackupNotFound)?;

            // Update backup status to restoring
            let mut updated_backup = backup;
            updated_backup.status = BackupStatus::Restoring;
            env.storage().instance().set(&backup_key, &updated_backup);

            storage_locations.push_back(backup.storage_location.clone());
        }

        // Log restoration
        Self::log_action(
            env,
            0,
            "restored".to_string(),
            format!("Restoration started from restore point {}", restore_point_id),
            admin,
        );

        Ok(storage_locations)
    }

    // Get backup analytics
    pub fn get_backup_analytics(env: Env) -> Result<Map<Symbol, u64>, BackupError> {
        // Verify service is initialized
        if !env.storage().instance().has(&BACKUP_SERVICE) {
            return Err(BackupError::InvalidConfig);
        }

        let mut analytics = Map::new(&env);
        
        // Get counters
        let backup_counter: u64 = env.storage().instance()
            .get(&Symbol::short("backup_counter"))
            .unwrap_or(0u64);
        let schedule_counter: u64 = env.storage().instance()
            .get(&Symbol::short("schedule_counter"))
            .unwrap_or(0u64);
        let restore_counter: u64 = env.storage().instance()
            .get(&Symbol::short("restore_counter"))
            .unwrap_or(0u64);

        analytics.set(Symbol::short("total_backups"), backup_counter);
        analytics.set(Symbol::short("total_schedules"), schedule_counter);
        analytics.set(Symbol::short("total_restore_points"), restore_counter);

        Ok(analytics)
    }

    // ========== HELPER FUNCTIONS ==========

    fn generate_encryption_key(env: Env, data_hash: &BytesN<32>) -> BytesN<32> {
        // Simplified key generation - in production would use proper cryptographic key derivation
        let mut key_bytes = [0u8; 32];
        for i in 0..32 {
            key_bytes[i] = data_hash.as_slice()[i].wrapping_add(env.ledger().timestamp() as u8);
        }
        BytesN::from_array(&key_bytes)
    }

    fn calculate_checksum(env: Env, data_hash: &BytesN<32>, size: u64) -> BytesN<32> {
        // Simplified checksum calculation - in production would use proper cryptographic hash
        let mut checksum_bytes = [0u8; 32];
        let hash_bytes = data_hash.as_slice();
        let size_bytes = size.to_be_bytes();
        
        for i in 0..16 {
            checksum_bytes[i] = hash_bytes[i];
            checksum_bytes[i + 16] = size_bytes[i % 8];
        }
        
        BytesN::from_array(&checksum_bytes)
    }

    fn log_action(env: Env, backup_id: u64, action: String, details: String, performer: Address) {
        let log_counter: u64 = env.storage().instance()
            .get(&Symbol::short("log_counter"))
            .unwrap_or(0u64);
        let new_log_id = log_counter + 1;

        let log_entry = BackupLog {
            id: new_log_id,
            backup_id,
            action,
            details,
            performer,
            timestamp: env.ledger().timestamp(),
        };

        let log_key = Symbol::short(&format!("log_{}", new_log_id));
        env.storage().instance().set(&log_key, &log_entry);
        env.storage().instance().set(&Symbol::short("log_counter"), &new_log_id);
    }
}
