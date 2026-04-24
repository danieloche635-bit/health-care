# Contributing to Healthcare Drips

Thank you for your interest in contributing to Healthcare Drips! This document provides guidelines and information for contributors who want to help build and improve our Web3 healthcare platform on Stellar.

## Table of Contents

- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Contributor Types](#contributor-types)
- [How to Contribute](#how-to-contribute)
- [Code Guidelines](#code-guidelines)
- [Testing](#testing)
- [Pull Request Process](#pull-request-process)
- [Issue Guidelines](#issue-guidelines)
- [Community Guidelines](#community-guidelines)
- [Rewards](#rewards)

## Getting Started

### Prerequisites

- **Rust 1.70+** - For smart contract development
- **Soroban CLI** - Stellar contract deployment tool
- **Node.js 18+** - For frontend development
- **Git** - Version control
- **Stellar Account** - With testnet XLM for deployment

### Installation

1. **Clone the repository**
   ```bash
   git clone https://github.com/akordavid373/Healthcare-Drips-Stellar.git
   cd Healthcare-Drips-Stellar
   ```

2. **Install Rust and Soroban**
   ```bash
   # Install Rust
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   
   # Install Soroban CLI
   cargo install soroban-cli
   ```

3. **Install Node.js dependencies**
   ```bash
   cd frontend
   npm install
   cd ..
   ```

## Development Setup

### Smart Contract Development

1. **Build the contract**
   ```bash
   cargo build --target wasm32v1-none --release
   ```

2. **Run tests**
   ```bash
   cargo test
   ```

3. **Deploy to testnet**
   ```bash
   soroban contract deploy \
     --wasm target/wasm32v1-none/release/healthcare_drips.wasm \
     --source $SECRET_KEY \
     --network testnet
   ```

### Frontend Development

1. **Start development server**
   ```bash
   cd frontend
   npm start
   ```

2. **Build for production**
   ```bash
   npm run build
   ```

## Contributor Types

### 1. Medical Contributors
- **Requirements**: Valid medical license, verified credentials
- **Roles**: Case review, medical consultation, treatment verification
- **Application**: Use the [Contributor Application](.github/ISSUE_TEMPLATE/contributor-application.md) template

### 2. Technical Contributors
- **Requirements**: Programming experience, blockchain knowledge
- **Roles**: Smart contract development, frontend development, security auditing
- **Application**: Submit a pull request with your contributions

### 3. Community Contributors
- **Requirements**: Community management experience
- **Roles**: Moderation, user support, documentation
- **Application**: Participate in community discussions and demonstrate value

## How to Contribute

### 1. Find an Issue
- Browse [open issues](https://github.com/akordavid373/Healthcare-Drips-Stellar/issues)
- Look for issues labeled `good first issue` for beginners
- Check the [100 Development Issues](healthcare-drips-issues.md) list

### 2. Claim an Issue
- Comment on the issue with your intent to work on it
- Wait for assignment from maintainers
- Create a fork of the repository

### 3. Work on the Issue
- Create a feature branch: `git checkout -b feature/issue-number-description`
- Follow the code guidelines
- Write tests for your changes
- Document your changes

### 4. Submit a Pull Request
- Push your branch: `git push origin feature/issue-number-description`
- Open a pull request with a clear description
- Link the related issue number
- Wait for review and merge

## Code Guidelines

### Smart Contract Guidelines

1. **Security First**
   - Always validate inputs
   - Use proper access controls
   - Implement reentrancy protection where needed
   - Follow Soroban best practices

2. **Code Style**
   - Use `cargo fmt` for formatting
   - Use `cargo clippy` for linting
   - Document all public functions
   - Write comprehensive tests

3. **Gas Optimization**
   - Minimize storage operations
   - Use efficient data structures
   - Batch operations when possible

### Frontend Guidelines

1. **Component Structure**
   ```typescript
   // Use functional components with hooks
   const Component = ({ prop1, prop2 }: Props) => {
     // Component logic
     return <div>{/* JSX */}</div>;
   };
   ```

2. **Stellar Integration**
   - Use official Stellar SDK
   - Handle wallet connections properly
   - Implement proper error handling
   - Support multiple wallets (Freighter, etc.)

3. **UI/UX**
   - Use Tailwind CSS for styling
   - Follow accessibility guidelines
   - Implement responsive design
   - Add loading states and error messages

## Testing

### Smart Contract Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::Env;

    #[test]
    fn test_function_name() {
        let env = Env::default();
        // Test implementation
    }
}
```

### Frontend Tests

```typescript
import { render, screen } from '@testing-library/react';
import { Component } from './Component';

test('renders component correctly', () => {
  render(<Component />);
  expect(screen.getByText('Expected Text')).toBeInTheDocument();
});
```

### Running Tests

```bash
# Smart contract tests
cargo test

# Frontend tests
cd frontend
npm test
```

## Pull Request Process

### PR Checklist

- [ ] Code follows project style guidelines
- [ ] Self-review of the code
- [ ] Code builds successfully without errors
- [ ] All tests pass
- [ ] Documentation is updated
- [ ] Commit messages are clear and descriptive

### PR Template

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

## Testing
- [ ] Unit tests added/updated
- [ ] Integration tests added/updated
- [ ] Manual testing completed

## Related Issue
Fixes #issue_number

## Screenshots (if applicable)
Add screenshots for UI changes
```

## Issue Guidelines

### Bug Reports

Use the following template for bug reports:

```markdown
**Bug Description**
Clear description of the bug

**Steps to Reproduce**
1. Go to...
2. Click on...
3. See error

**Expected Behavior**
What should happen

**Actual Behavior**
What actually happens

**Environment**
- OS: [e.g. Windows 10, macOS 13.0]
- Browser: [e.g. Chrome 108, Safari 16]
- Version: [e.g. v1.2.3]
```

### Feature Requests

```markdown
**Feature Description**
Clear description of the feature

**Problem Statement**
What problem does this solve?

**Proposed Solution**
How should this be implemented?

**Alternatives Considered**
Other approaches you've thought about

**Additional Context**
Any other relevant information
```

## Community Guidelines

### Code of Conduct

1. **Be Respectful**
   - Treat everyone with respect
   - Welcome newcomers and help them learn
   - Be inclusive and considerate

2. **Be Professional**
   - Keep discussions focused and productive
   - Use appropriate language
   - Respect different opinions and perspectives

3. **Be Collaborative**
   - Work together to solve problems
   - Share knowledge and experience
   - Help others when you can

4. **Be Ethical**
   - Follow medical ethics and privacy standards
   - Protect patient information
   - Maintain professional boundaries

### Communication Channels

- **GitHub Issues**: For bug reports and feature requests
- **GitHub Discussions**: For general questions and ideas
- **Discord**: For real-time chat and collaboration (coming soon)

## Rewards

### Contributor Rewards

Contributors can earn HCT (Healthcare Token) rewards for their contributions:

| Contribution Type | Reward (HCT) | Requirements |
|------------------|-------------|-------------|
| Bug Fix | 50-200 | Based on severity and complexity |
| New Feature | 100-500 | Based on impact and implementation |
| Documentation | 25-100 | Based on quality and completeness |
| Code Review | 25-50 | Per thorough review |
| Security Audit | 200-1000 | Based on findings and severity |

### Medical Contributor Rewards

Medical contributors can earn additional rewards for their expertise:

| Activity | Reward (HCT) | Requirements |
|----------|-------------|-------------|
| Case Review | 100-300 | Verified medical credentials |
| Medical Consultation | 150-400 | Specialized expertise |
| Treatment Verification | 200-500 | Board certification required |

### Reward Distribution

- Rewards are distributed monthly
- Contributors must maintain a good standing
- Rewards are paid in HCT tokens
- Bonus rewards for exceptional contributions

## Getting Help

If you need help or have questions:

1. **Check the documentation** - Read the README and existing docs
2. **Search existing issues** - Your question might already be answered
3. **Ask in Discussions** - Start a new discussion for general questions
4. **Contact maintainers** - Reach out to the project maintainers directly

## Security

If you discover a security vulnerability:

1. **Do not open a public issue**
2. **Email us at**: security@healthcaredrips.com
3. **Include details**: Vulnerability description, steps to reproduce
4. **Wait for response** - We'll acknowledge within 48 hours

## License

By contributing to Healthcare Drips, you agree that your contributions will be licensed under the MIT License.

---

Thank you for contributing to Healthcare Drips! Your contributions help make healthcare more accessible and affordable through blockchain technology. 

For questions, reach out to us at [contributors@healthcaredrips.com](mailto:contributors@healthcaredrips.com).
