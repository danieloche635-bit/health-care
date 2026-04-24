#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec, Map,
    BytesN, String
};

// ========== CONSTANTS ==========
const STORAGE_SERVICE: Symbol = Symbol::short("ST");
const STORAGE_CONFIG: Symbol = Symbol::short("SC");
const FILE_METADATA: Symbol = Symbol::short("FM");
const CDN_CONFIG: Symbol = Symbol::short("CC");
const ACCESS_LOG: Symbol = Symbol::short("AL");
const ANALYTICS: Symbol = Symbol::short("AN");

// ========== TYPES ==========
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum FileType {
    Image = 0,
    Document = 1,
    Video = 2,
    Audio = 3,
    Archive = 4,
    MedicalRecord = 5,
    Other = 6,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum AccessLevel {
    Public = 0,
    Private = 1,
    Restricted = 2,
    Confidential = 3,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum CompressionType {
    None = 0,
    Gzip = 1,
    Brotli = 2,
    Zstd = 3,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageConfig {
    pub admin: Address,
    pub s3_bucket: String,
    pub s3_region: String,
    pub cdn_domain: String,
    pub encryption_enabled: bool,
    pub compression_enabled: bool,
    pub versioning_enabled: bool,
    pub max_file_size: u64, // in bytes
    pub allowed_file_types: Vec<FileType>,
    pub retention_period: u64, // in seconds
    pub created: u64,
    pub updated: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileMetadata {
    pub id: u64,
    pub name: String,
    pub file_type: FileType,
    mime_type: String,
    size: u64,
    original_size: u64,
    checksum: BytesN<32>,
    encrypted_key: BytesN<32>,
    s3_key: String,
    cdn_url: String,
    access_level: AccessLevel,
    owner: Address,
    compression_type: CompressionType,
    version: u32,
    parent_file_id: Option<u64>, // For versioning
    upload_timestamp: u64,
    last_accessed: u64,
    access_count: u64,
    is_deleted: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CDNConfig {
    pub distribution_id: String,
    pub domain_name: String,
    pub cache_ttl: u64, // in seconds
    pub geo_restriction_enabled: bool,
    pub allowed_countries: Vec<String>,
    pub blocked_countries: Vec<String>,
    pub ssl_enabled: bool,
    pub custom_headers: Map<String, String>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessLog {
    pub id: u64,
    pub file_id: u64,
    pub accessor: Address,
    pub action: String, // "upload", "download", "view", "delete"
    pub ip_address: String, // Simplified - would store actual IP
    pub user_agent: String,
    pub timestamp: u64,
    pub success: bool,
    pub error_message: Option<String>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageAnalytics {
    pub total_files: u64,
    pub total_storage_used: u64, // in bytes
    pub total_bandwidth_used: u64, // in bytes
    pub compression_savings: u64, // in bytes
    pub cdn_requests: u64,
    pub cdn_bandwidth: u64, // in bytes
    pub cache_hit_ratio: f32,
    pub avg_file_size: u64,
    pub most_accessed_files: Vec<u64>, // File IDs
    pub upload_count: u64,
    pub download_count: u64,
}

// ========== ERRORS ==========
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum StorageError {
    NotAuthorized = 1,
    InvalidConfig = 2,
    FileNotFound = 3,
    AccessDenied = 4,
    FileTooLarge = 5,
    UnsupportedFileType = 6,
    StorageError = 7,
    CDNSError = 8,
    EncryptionError = 9,
    CompressionError = 10,
    QuotaExceeded = 11,
}

// ========== CONTRACT ==========
#[contract]
pub struct StorageService;

#[contractimpl]
impl StorageService {
    // Initialize storage service
    pub fn initialize(env: Env, admin: Address, config: StorageConfig) -> Result<(), StorageError> {
        // Check if already initialized
        if env.storage().instance().has(&STORAGE_SERVICE) {
            return Err(StorageError::InvalidConfig);
        }

        // Verify admin is authorized
        admin.require_auth();

        // Store configuration
        env.storage().instance().set(&STORAGE_CONFIG, &config);
        
        // Initialize counters
        env.storage().instance().set(&Symbol::short("file_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("access_counter"), &0u64);
        env.storage().instance().set(&Symbol::short("storage_used"), &0u64);

        // Mark as initialized
        env.storage().instance().set(&STORAGE_SERVICE, &true);

        Ok(())
    }

    // Upload file
    pub fn upload_file(
        env: Env,
        owner: Address,
        name: String,
        file_type: FileType,
        mime_type: String,
        size: u64,
        checksum: BytesN<32>,
        access_level: AccessLevel,
    ) -> Result<u64, StorageError> {
        // Verify service is initialized
        if !env.storage().instance().has(&STORAGE_SERVICE) {
            return Err(StorageError::InvalidConfig);
        }

        // Get config
        let config: StorageConfig = env.storage().instance()
            .get(&STORAGE_CONFIG)
            .unwrap();

        // Verify file type is allowed
        if !config.allowed_file_types.contains(&file_type) {
            return Err(StorageError::UnsupportedFileType);
        }

        // Check file size limit
        if size > config.max_file_size {
            return Err(StorageError::FileTooLarge);
        }

        // Check storage quota (simplified)
        let current_storage: u64 = env.storage().instance()
            .get(&Symbol::short("storage_used"))
            .unwrap_or(0u64);
        
        if current_storage + size > 10_000_000_000 { // 10GB limit
            return Err(StorageError::QuotaExceeded);
        }

        owner.require_auth();

        // Generate file metadata
        let file_counter: u64 = env.storage().instance()
            .get(&Symbol::short("file_counter"))
            .unwrap_or(0u64);
        let new_file_id = file_counter + 1;

        // Generate S3 key
        let s3_key = format!("files/{}/{}/{}", owner, new_file_id, name);

        // Generate CDN URL
        let cdn_url = format!("https://{}/{}", config.cdn_domain, s3_key);

        // Generate encryption key if enabled
        let encrypted_key = if config.encryption_enabled {
            Self::generate_encryption_key(env, &checksum)
        } else {
            BytesN::from_array(&[0; 32])
        };

        // Determine compression type
        let compression_type = if config.compression_enabled {
            Self::get_optimal_compression(file_type)
        } else {
            CompressionType::None
        };

        // Calculate compressed size (simplified)
        let compressed_size = if compression_type != CompressionType::None {
            (size as f32 * 0.7) as u64 // 30% compression
        } else {
            size
        };

        let metadata = FileMetadata {
            id: new_file_id,
            name,
            file_type,
            mime_type,
            size: compressed_size,
            original_size: size,
            checksum,
            encrypted_key,
            s3_key,
            cdn_url,
            access_level,
            owner,
            compression_type,
            version: 1,
            parent_file_id: None,
            upload_timestamp: env.ledger().timestamp(),
            last_accessed: env.ledger().timestamp(),
            access_count: 0,
            is_deleted: false,
        };

        // Store file metadata
        let file_key = Symbol::short(&format!("file_{}", new_file_id));
        env.storage().instance().set(&file_key, &metadata);

        // Update counters
        env.storage().instance().set(&Symbol::short("file_counter"), &new_file_id);
        env.storage().instance().set(&Symbol::short("storage_used"), &(current_storage + compressed_size));

        // Log upload
        Self::log_access(env, new_file_id, owner, "upload".to_string(), true, None);

        Ok(new_file_id)
    }

    // Download file
    pub fn download_file(
        env: Env,
        requester: Address,
        file_id: u64,
    ) -> Result<String, StorageError> {
        // Get file metadata
        let file_key = Symbol::short(&format!("file_{}", file_id));
        let mut metadata: FileMetadata = env.storage().instance()
            .get(&file_key)
            .ok_or(StorageError::FileNotFound)?;

        // Check if file is deleted
        if metadata.is_deleted {
            return Err(StorageError::FileNotFound);
        }

        // Check access permissions
        if !Self::check_access_permission(env, &metadata, requester) {
            return Err(StorageError::AccessDenied);
        }

        requester.require_auth();

        // Update access statistics
        metadata.last_accessed = env.ledger().timestamp();
        metadata.access_count += 1;
        env.storage().instance().set(&file_key, &metadata);

        // Log download
        Self::log_access(env, file_id, requester, "download".to_string(), true, None);

        // Return CDN URL
        Ok(metadata.cdn_url.clone())
    }

    // Create file version
    pub fn create_file_version(
        env: Env,
        owner: Address,
        parent_file_id: u64,
        name: String,
        size: u64,
        checksum: BytesN<32>,
    ) -> Result<u64, StorageError> {
        // Get parent file
        let parent_key = Symbol::short(&format!("file_{}", parent_file_id));
        let parent_metadata: FileMetadata = env.storage().instance()
            .get(&parent_key)
            .ok_or(StorageError::FileNotFound)?;

        // Verify owner
        if parent_metadata.owner != owner {
            return Err(StorageError::NotAuthorized);
        }

        owner.require_auth();

        // Get config
        let config: StorageConfig = env.storage().instance()
            .get(&STORAGE_CONFIG)
            .unwrap();

        if !config.versioning_enabled {
            return Err(StorageError::InvalidConfig);
        }

        // Create new version
        let file_counter: u64 = env.storage().instance()
            .get(&Symbol::short("file_counter"))
            .unwrap_or(0u64);
        let new_file_id = file_counter + 1;

        let s3_key = format!("files/{}/{}/v{}", owner, parent_file_id, parent_metadata.version + 1);
        let cdn_url = format!("https://{}/{}", config.cdn_domain, s3_key);

        let encrypted_key = if config.encryption_enabled {
            Self::generate_encryption_key(env, &checksum)
        } else {
            BytesN::from_array(&[0; 32])
        };

        let metadata = FileMetadata {
            id: new_file_id,
            name,
            file_type: parent_metadata.file_type,
            mime_type: parent_metadata.mime_type.clone(),
            size,
            original_size: size,
            checksum,
            encrypted_key,
            s3_key,
            cdn_url,
            access_level: parent_metadata.access_level,
            owner,
            compression_type: parent_metadata.compression_type,
            version: parent_metadata.version + 1,
            parent_file_id: Some(parent_file_id),
            upload_timestamp: env.ledger().timestamp(),
            last_accessed: env.ledger().timestamp(),
            access_count: 0,
            is_deleted: false,
        };

        // Store new version
        let file_key = Symbol::short(&format!("file_{}", new_file_id));
        env.storage().instance().set(&file_key, &metadata);

        // Update counters
        env.storage().instance().set(&Symbol::short("file_counter"), &new_file_id);

        // Log version creation
        Self::log_access(env, new_file_id, owner, "version_created".to_string(), true, None);

        Ok(new_file_id)
    }

    // Delete file
    pub fn delete_file(
        env: Env,
        owner: Address,
        file_id: u64,
    ) -> Result<(), StorageError> {
        // Get file metadata
        let file_key = Symbol::short(&format!("file_{}", file_id));
        let mut metadata: FileMetadata = env.storage().instance()
            .get(&file_key)
            .ok_or(StorageError::FileNotFound)?;

        // Verify owner
        if metadata.owner != owner {
            return Err(StorageError::NotAuthorized);
        }

        owner.require_auth();

        // Mark as deleted (soft delete)
        metadata.is_deleted = true;
        env.storage().instance().set(&file_key, &metadata);

        // Update storage used
        let current_storage: u64 = env.storage().instance()
            .get(&Symbol::short("storage_used"))
            .unwrap_or(0u64);
        env.storage().instance().set(&Symbol::short("storage_used"), &(current_storage - metadata.size));

        // Log deletion
        Self::log_access(env, file_id, owner, "delete".to_string(), true, None);

        Ok(())
    }

    // Configure CDN
    pub fn configure_cdn(
        env: Env,
        admin: Address,
        cdn_config: CDNConfig,
    ) -> Result<(), StorageError> {
        // Get config to verify admin
        let config: StorageConfig = env.storage().instance()
            .get(&STORAGE_CONFIG)
            .ok_or(StorageError::InvalidConfig)?;

        // Verify admin authorization
        if admin != config.admin {
            return Err(StorageError::NotAuthorized);
        }

        admin.require_auth();

        // Store CDN configuration
        env.storage().instance().set(&CDN_CONFIG, &cdn_config);

        Ok(())
    }

    // Get file analytics
    pub fn get_storage_analytics(env: Env) -> Result<StorageAnalytics, StorageError> {
        // Verify service is initialized
        if !env.storage().instance().has(&STORAGE_SERVICE) {
            return Err(StorageError::InvalidConfig);
        }

        let file_counter: u64 = env.storage().instance()
            .get(&Symbol::short("file_counter"))
            .unwrap_or(0u64);
        let storage_used: u64 = env.storage().instance()
            .get(&Symbol::short("storage_used"))
            .unwrap_or(0u64);

        // Simplified analytics calculation
        let avg_file_size = if file_counter > 0 { storage_used / file_counter } else { 0 };
        let compression_savings = storage_used / 10; // Simplified 10% savings

        let analytics = StorageAnalytics {
            total_files: file_counter,
            total_storage_used: storage_used,
            total_bandwidth_used: storage_used * 2, // Simplified
            compression_savings,
            cdn_requests: file_counter * 5, // Simplified
            cdn_bandwidth: storage_used * 3, // Simplified
            cache_hit_ratio: 0.85, // Simplified 85% hit ratio
            avg_file_size,
            most_accessed_files: Vec::new(&env), // Would calculate from access logs
            upload_count: file_counter,
            download_count: file_counter * 3, // Simplified
        };

        Ok(analytics)
    }

    // Get file info
    pub fn get_file_info(env: Env, requester: Address, file_id: u64) -> Result<FileMetadata, StorageError> {
        // Get file metadata
        let file_key = Symbol::short(&format!("file_{}", file_id));
        let metadata: FileMetadata = env.storage().instance()
            .get(&file_key)
            .ok_or(StorageError::FileNotFound)?;

        // Check access permissions
        if !Self::check_access_permission(env, &metadata, requester) {
            return Err(StorageError::AccessDenied);
        }

        Ok(metadata)
    }

    // ========== HELPER FUNCTIONS ==========

    fn check_access_permission(env: Env, metadata: &FileMetadata, requester: Address) -> bool {
        match metadata.access_level {
            AccessLevel::Public => true,
            AccessLevel::Private => metadata.owner == requester,
            AccessLevel::Restricted => {
                // Check if requester has access rights (simplified)
                metadata.owner == requester
            }
            AccessLevel::Confidential => {
                // Only owner can access
                metadata.owner == requester
            }
        }
    }

    fn generate_encryption_key(env: Env, checksum: &BytesN<32>) -> BytesN<32> {
        // Simplified key generation
        let mut key_bytes = [0u8; 32];
        let checksum_bytes = checksum.as_slice();
        let timestamp_bytes = env.ledger().timestamp().to_be_bytes();
        
        for i in 0..16 {
            key_bytes[i] = checksum_bytes[i];
            key_bytes[i + 16] = timestamp_bytes[i % 8];
        }
        
        BytesN::from_array(&key_bytes)
    }

    fn get_optimal_compression(file_type: FileType) -> CompressionType {
        match file_type {
            FileType::Image => CompressionType::None, // Images are usually already compressed
            FileType::Document => CompressionType::Gzip,
            FileType::Video => CompressionType::None, // Videos are already compressed
            FileType::Audio => CompressionType::None, // Audio is usually compressed
            FileType::Archive => CompressionType::None, // Archives are already compressed
            FileType::MedicalRecord => CompressionType::Gzip,
            FileType::Other => CompressionType::Gzip,
        }
    }

    fn log_access(env: Env, file_id: u64, accessor: Address, action: String, success: bool, error_message: Option<String>) {
        let access_counter: u64 = env.storage().instance()
            .get(&Symbol::short("access_counter"))
            .unwrap_or(0u64);
        let new_log_id = access_counter + 1;

        let log_entry = AccessLog {
            id: new_log_id,
            file_id,
            accessor,
            action,
            ip_address: "127.0.0.1".to_string(), // Simplified
            user_agent: "Healthcare-Drips/1.0".to_string(), // Simplified
            timestamp: env.ledger().timestamp(),
            success,
            error_message,
        };

        let log_key = Symbol::short(&format!("access_{}", new_log_id));
        env.storage().instance().set(&log_key, &log_entry);
        env.storage().instance().set(&Symbol::short("access_counter"), &new_log_id);
    }
}
