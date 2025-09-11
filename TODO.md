# TODO

## Critical Priority (Security & Correctness)

### Input Validation & Limits
- [ ] Add maximum paste size limit (10MB recommended)
- [ ] Validate MIME types against allowed list
- [ ] Sanitize file names and content
- [ ] Add title length validation (255 chars max)
- [ ] Implement request body size limits

### Rate Limiting
- [ ] Implement per-IP rate limiting for write operations (CREATE, UPDATE, DELETE)
- [ ] Add global rate limiting for expensive operations
- [ ] Configure rate limit headers in responses
- [ ] Add rate limit storage (Redis or in-memory)

### Error Handling
- [ ] Create proper error response types
- [ ] Prevent internal error details from leaking to clients
- [ ] Add request tracing with correlation IDs
- [ ] Implement structured logging for errors
- [ ] Sanitize database errors before returning to users

### Authentication & Authorization
- [ ] Protect destructive operations (UPDATE, DELETE)
- [ ] Implement API key or JWT-based authentication
- [ ] Add role-based access control (RBAC)
- [ ] Secure admin endpoints

### CORS & Security Headers
- [ ] Configure CORS properly for API endpoints
- [ ] Add security headers (CSP, X-Frame-Options, etc.)
- [ ] Implement CSRF protection for state-changing operations

## High Priority (Quality & Testing)

### Testing Infrastructure
- [ ] Add unit tests for business logic
- [ ] Create integration tests for API endpoints
- [ ] Add database migration tests
- [ ] Implement property-based tests for validators
- [ ] Set up test fixtures and factories
- [ ] Add CI/CD pipeline with test automation
- [ ] Configure code coverage reporting

### Documentation
- [ ] Add module-level documentation
- [ ] Document all public APIs with examples
- [ ] Create comprehensive README with setup instructions
- [ ] Add API documentation (OpenAPI/Swagger)
- [ ] Document environment variables and configuration
- [ ] Add architecture decision records (ADRs)

## Medium Priority (Architecture & Maintainability)

### Code Architecture
- [ ] Extract service layer from HTTP handlers
- [ ] Implement proper DTO/domain model separation
- [ ] Create Result type wrapper for HTTP responses
- [ ] Add dependency injection for better testability
- [ ] Implement repository pattern consistently

### Code Quality
- [ ] Fix clippy warnings (derive Default for HighlighterBuilder)
- [ ] Restrict visibility of internal methods (RequestId methods)
- [ ] Configure stricter clippy lints
- [ ] Add #[deny(warnings)] to main.rs
- [ ] Set up pre-commit hooks for formatting and linting

### Performance Optimizations
- [ ] Cache Highlighter instances instead of recreating
- [ ] Implement pagination for list operations
- [ ] Add request/response compression middleware
- [ ] Use Arc for shared immutable data (templates)
- [ ] Add database query optimization and indexing
- [ ] Implement caching layer (Redis)

## Low Priority (Features & Enhancements)

### Features
- [ ] Add paste expiration functionality
- [ ] Implement paste versioning/history
- [ ] Add syntax highlighting language detection
- [ ] Create paste collections/folders
- [ ] Add search functionality
- [ ] Implement paste sharing with custom URLs

### Monitoring & Observability
- [ ] Add metrics collection (Prometheus)
- [ ] Implement distributed tracing (OpenTelemetry)
- [ ] Create health check endpoints
- [ ] Add performance monitoring
- [ ] Set up alerting rules

### Development Experience
- [ ] Add development environment setup script
- [ ] Create Docker development environment
- [ ] Add database seeding for development
- [ ] Configure hot-reloading for development
- [ ] Add makefile for common tasks

### Deployment & Operations
- [ ] Create production Dockerfile
- [ ] Add Kubernetes manifests
- [ ] Configure database migrations strategy
- [ ] Add backup and restore procedures
- [ ] Create operational runbooks

## Technical Debt

### Existing TODOs from Code
- [ ] Add pagination support (noted in multiple places)
- [ ] Implement proper MIME type validation
- [ ] Add paste deletion endpoint
- [ ] Improve error messages and user feedback

### Dependency Management
- [ ] Audit dependencies for security vulnerabilities (cargo-audit)
- [ ] Review if all Tower middleware features are needed
- [ ] Evaluate lighter alternatives to inkjet for syntax highlighting
- [ ] Keep dependencies up to date

## Completed
- [x] Initial application structure
- [x] Basic CRUD operations
- [x] Syntax highlighting with inkjet
- [x] Database integration with SQLx
- [x] Static asset serving
- [x] Release build optimizations