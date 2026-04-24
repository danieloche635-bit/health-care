# Healthcare Drips - Project Structure

This document provides an overview of the Healthcare Drips project structure and organization.

## Repository Overview

Healthcare Drips is a Web3 healthcare platform built on Stellar/Soroban that enables recurring insurance premium payments and contributor-driven issue management for medical insurance claims.

## Directory Structure

```
healthcare-drips/
|
|--- .github/                          # GitHub configuration
|    |--- ISSUE_TEMPLATE/               # Issue templates
|    |    |--- contributor-application.md
|    |    |--- healthcare-funding-request.md
|
|--- docs/                             # Documentation
|    |--- CONTRIBUTING.md              # Contributing guidelines (legacy)
|    |--- CONTRIBUTOR-GUIDE.md         # Contributor guide
|    |--- ISSUES_AND_ACCEPTANCE_CRITERIA.md
|    |--- PLATFORM-LAUNCH-STRATEGY.md
|    |--- REPOSITORY-NAME-CHANGE.md
|    |--- WEB3-CONTRIBUTOR-PLATFORM.md
|
|--- frontend/                         # React frontend application
|    |--- package.json                 # Frontend dependencies
|    |--- src/                         # Frontend source code
|
|--- scripts/                          # Deployment and utility scripts
|    |--- build.sh                     # Build script
|    |--- deploy.rs                    # Rust deployment script
|    |--- deploy.sh                    # Shell deployment script
|
|--- src/                              # Smart contract source code
|    |--- healthcare_drips.rs           # Main contract implementation
|    |--- lib.rs                       # Module exports
|    |--- main.rs                      # Contract entry point
|    |--- tests.rs                     # Contract tests
|
|--- Web-client/                       # Additional web client (12 items)
|
|--- .env.example                      # Environment variables template
|--- .gitignore                        # Git ignore rules
|--- CONTRIBUTING.md                   # Main contributing guidelines
|--- Cargo.toml                        # Rust project configuration
|--- LICENSE                           # MIT License
|--- README.md                         # Main project documentation
|--- healthcare-drips-issues.md       # 100 development issues list
```

## Core Components

### 1. Smart Contracts (`src/`)

The core smart contract implementation written in Rust for Soroban:

- **`healthcare_drips.rs`**: Main contract with all business logic
- **`lib.rs`**: Module exports
- **`main.rs`**: Contract entry point
- **`tests.rs`**: Comprehensive test suite

### 2. Frontend (`frontend/`)

React-based web application for user interaction:

- **Stellar SDK Integration**: Connects to Soroban contracts
- **Freighter Wallet Support**: For Stellar wallet connections
- **Modern UI**: Built with React, Tailwind CSS, and Lucide icons

### 3. Documentation (`docs/`)

Comprehensive documentation covering:

- **Contributor Guidelines**: How to contribute to the platform
- **Issue Management**: Detailed issue types and acceptance criteria
- **Platform Strategy**: Launch and growth strategies
- **Technical Guides**: Development and deployment instructions

### 4. Scripts (`scripts/`)

Automation scripts for development and deployment:

- **Build Scripts**: Compile contracts and frontend
- **Deployment Scripts**: Deploy to testnet/mainnet
- **Utility Scripts**: Development helpers

## Key Features

### Smart Contract Features

1. **Premium Drip System**: Automated recurring insurance payments
2. **Issue Management**: Contributor-driven medical funding requests
3. **Multi-Signature**: Secure approval mechanisms
4. **Reputation System**: Contributor levels and rewards
5. **Role-Based Access**: Granular permission control

### Frontend Features

1. **Patient Dashboard**: Manage premiums and funding requests
2. **Contributor Portal**: Review and vote on medical cases
3. **Admin Panel**: System management and oversight
4. **Wallet Integration**: Seamless Stellar wallet connections
5. **Real-time Updates**: Live status tracking

## Technology Stack

### Backend/Smart Contracts
- **Rust**: Smart contract development language
- **Soroban SDK**: Stellar smart contract framework
- **Stellar Blockchain**: Low-cost, fast transactions

### Frontend
- **React**: Modern web framework
- **TypeScript**: Type-safe JavaScript
- **Tailwind CSS**: Utility-first CSS framework
- **Stellar SDK**: Blockchain integration
- **Freighter API**: Wallet connectivity

### Development Tools
- **Cargo**: Rust package manager
- **Soroban CLI**: Contract deployment tool
- **Node.js**: Frontend runtime
- **Git**: Version control

## Issue Types

The platform supports 8 types of medical funding requests:

1. **EMERGENCY_TREATMENT**: Critical medical emergencies
2. **SURGERY**: Surgical procedures
3. **PREVENTIVE_CARE**: Preventive medical care
4. **CHRONIC_CONDITION**: Long-term condition management
5. **MENTAL_HEALTH**: Mental health treatments
6. **REHABILITATION**: Rehabilitation services
7. **MEDICAL_EQUIPMENT**: Medical equipment funding
8. **RESEARCH_FUNDING**: Medical research projects

## Contributor Levels

5-tier reputation system for contributors:

1. **Junior**: 1-5 contributions
2. **Intermediate**: 6-15 contributions
3. **Senior**: 16-30 contributions
4. **Expert**: 31-50 contributions
5. **Master**: 51+ contributions

## Development Workflow

### 1. Setup
```bash
# Clone repository
git clone https://github.com/akordavid373/Healthcare-Drips-Stellar.git
cd Healthcare-Drips-Stellar

# Install dependencies
cargo install soroban-cli
cd frontend && npm install
```

### 2. Development
```bash
# Build contracts
cargo build --target wasm32v1-none --release

# Run tests
cargo test

# Start frontend
cd frontend && npm start
```

### 3. Deployment
```bash
# Deploy to testnet
soroban contract deploy --wasm target/wasm32v1-none/release/healthcare_drips.wasm --source $SECRET_KEY --network testnet
```

## Security Features

- **Multi-Signature**: Enhanced security for large transactions
- **Role-Based Access**: Granular permission control
- **Input Validation**: Comprehensive parameter checking
- **Audit Trail**: Complete transaction history
- **Stellar Security**: Leverages Stellar's built-in security features

## Community & Governance

- **Contributor Verification**: Professional credential verification
- **Community Voting**: Democratic decision-making
- **Reputation System**: Merit-based rewards
- **Transparent Governance**: Open and accountable processes

## Next Steps for Contributors

1. **Review Documentation**: Read the main README and CONTRIBUTING.md
2. **Choose an Issue**: Browse the 100 development issues list
3. **Set Up Development**: Follow the setup instructions
4. **Join Community**: Participate in discussions and reviews
5. **Submit Contributions**: Follow the contribution guidelines

## Support

- **GitHub Issues**: For bug reports and feature requests
- **GitHub Discussions**: For general questions
- **Documentation**: Comprehensive guides in `/docs`
- **Contributing Guide**: Detailed contribution process in CONTRIBUTING.md

---

This project is ready for contributors to start working on issues and building the future of healthcare finance on Stellar!
