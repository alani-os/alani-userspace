#![cfg_attr(not(feature = "std"), no_std)]

//! Example userspace agents, applications, and integration-demo contracts.
//!
//! `alani-userspace` owns demonstration-facing public APIs for MVK examples,
//! agent manifests, user application manifests, and reusable fixtures. The
//! crate remains dependency-free and `no_std` compatible while sibling runtime,
//! library, cognition, and protocol repositories stabilize their public APIs.

pub mod agents;
pub mod apps;
pub mod examples;
pub mod fixtures;

pub use agents::{
    hello_agent_manifest, AgentDescriptor, AgentKind, AgentRegistry, AgentRunRecord,
    AgentRunRequest, AgentState, AGENTS_SCHEMA_VERSION, MAX_AGENTS, MAX_AGENT_INPUT_LEN,
    MAX_AGENT_NAME_LEN, MAX_AGENT_OUTPUT_LEN, MAX_AGENT_PROMPT_LEN,
};
pub use apps::{
    demo_app_descriptor, AppArgument, AppDescriptor, AppInstance, AppKind, AppLaunchPlan,
    AppRegistry, AppState, APPS_SCHEMA_VERSION, MAX_APPS, MAX_APP_ARGUMENT_LEN,
    MAX_APP_ENTRYPOINT_LEN, MAX_APP_NAME_LEN, MAX_APP_OUTPUT_LEN,
};
pub use examples::{
    mvk_demonstration_plan, ExampleDescriptor, ExampleKind, ExamplePlan, ExampleRegistry,
    ExampleStatus, ExampleStep, ExampleStepKind, EXAMPLES_SCHEMA_VERSION, MAX_EXAMPLES,
    MAX_EXAMPLE_DESCRIPTION_LEN, MAX_EXAMPLE_NAME_LEN, MAX_EXAMPLE_STEPS,
};
pub use fixtures::{
    audit_fixture, cognition_fixture, FixtureCatalog, FixtureDescriptor, FixtureKind,
    FixtureRecord, FIXTURES_SCHEMA_VERSION, MAX_FIXTURES, MAX_FIXTURE_LABEL_LEN,
    MAX_FIXTURE_PAYLOAD_LEN,
};

/// Repository name.
pub const REPOSITORY: &str = "alani-userspace";

/// Crate version.
pub const VERSION: &str = "0.1.0";

/// Public module names exposed by this crate.
pub const MODULES: &[&str] = &["examples", "agents", "apps", "fixtures"];

/// Feature bit for example demonstration plans.
pub const USERSPACE_FEATURE_EXAMPLES: u64 = 1 << 0;
/// Feature bit for userspace agent manifests and run records.
pub const USERSPACE_FEATURE_AGENTS: u64 = 1 << 1;
/// Feature bit for application launch plans.
pub const USERSPACE_FEATURE_APPS: u64 = 1 << 2;
/// Feature bit for reusable host-mode fixtures.
pub const USERSPACE_FEATURE_FIXTURES: u64 = 1 << 3;
/// Feature bit for MVK syscall demonstration planning.
pub const USERSPACE_FEATURE_MVK_SYSCALL_DEMO: u64 = 1 << 4;
/// Feature bit for cognition demo fixtures.
pub const USERSPACE_FEATURE_COGNITION_DEMO: u64 = 1 << 5;
/// Feature bit for audit verification demo fixtures.
pub const USERSPACE_FEATURE_AUDIT_DEMO: u64 = 1 << 6;
/// Feature bit for data classification and redaction validation.
pub const USERSPACE_FEATURE_REDACTION: u64 = 1 << 7;

/// All userspace feature bits known by this crate version.
pub const USERSPACE_KNOWN_FEATURES: u64 = USERSPACE_FEATURE_EXAMPLES
    | USERSPACE_FEATURE_AGENTS
    | USERSPACE_FEATURE_APPS
    | USERSPACE_FEATURE_FIXTURES
    | USERSPACE_FEATURE_MVK_SYSCALL_DEMO
    | USERSPACE_FEATURE_COGNITION_DEMO
    | USERSPACE_FEATURE_AUDIT_DEMO
    | USERSPACE_FEATURE_REDACTION;

/// Caller may inspect public userspace metadata.
pub const USERSPACE_RIGHT_READ: u64 = 1 << 0;
/// Caller may run example plans.
pub const USERSPACE_RIGHT_RUN_EXAMPLE: u64 = 1 << 1;
/// Caller may run userspace agents.
pub const USERSPACE_RIGHT_RUN_AGENT: u64 = 1 << 2;
/// Caller may launch user applications.
pub const USERSPACE_RIGHT_LAUNCH_APP: u64 = 1 << 3;
/// Caller may use cognition demonstration requests.
pub const USERSPACE_RIGHT_COGNITION: u64 = 1 << 4;
/// Caller may exercise memory demonstration paths.
pub const USERSPACE_RIGHT_MEMORY: u64 = 1 << 5;
/// Caller may read fixtures.
pub const USERSPACE_RIGHT_FIXTURE_READ: u64 = 1 << 6;
/// Caller may modify fixtures.
pub const USERSPACE_RIGHT_FIXTURE_WRITE: u64 = 1 << 7;
/// Caller may verify audit evidence.
pub const USERSPACE_RIGHT_AUDIT_VERIFY: u64 = 1 << 8;
/// Caller may propagate trace context.
pub const USERSPACE_RIGHT_TRACE: u64 = 1 << 9;
/// Caller has administrative userspace authority.
pub const USERSPACE_RIGHT_ADMIN: u64 = 1 << 10;

/// All userspace rights known by this crate version.
pub const USERSPACE_KNOWN_RIGHTS: u64 = USERSPACE_RIGHT_READ
    | USERSPACE_RIGHT_RUN_EXAMPLE
    | USERSPACE_RIGHT_RUN_AGENT
    | USERSPACE_RIGHT_LAUNCH_APP
    | USERSPACE_RIGHT_COGNITION
    | USERSPACE_RIGHT_MEMORY
    | USERSPACE_RIGHT_FIXTURE_READ
    | USERSPACE_RIGHT_FIXTURE_WRITE
    | USERSPACE_RIGHT_AUDIT_VERIFY
    | USERSPACE_RIGHT_TRACE
    | USERSPACE_RIGHT_ADMIN;

/// Trace flag indicating the event was sampled.
pub const TRACE_FLAG_SAMPLED: u32 = 1 << 0;
/// Trace flag indicating debug metadata may be attached by a trusted sink.
pub const TRACE_FLAG_DEBUG: u32 = 1 << 1;
/// Trace flag indicating a userspace boundary was crossed.
pub const TRACE_FLAG_USERSPACE_BOUNDARY: u32 = 1 << 2;
/// Trace flag indicating audit evidence must be preserved.
pub const TRACE_FLAG_AUDIT_REQUIRED: u32 = 1 << 3;

/// Trace flags known by this crate version.
pub const TRACE_KNOWN_FLAGS: u32 = TRACE_FLAG_SAMPLED
    | TRACE_FLAG_DEBUG
    | TRACE_FLAG_USERSPACE_BOUNDARY
    | TRACE_FLAG_AUDIT_REQUIRED;

/// Result alias for userspace validation and host-mode operations.
pub type UserspaceResult<T> = Result<T, UserspaceError>;

/// Error taxonomy for examples, agents, apps, fixtures, and demo syscalls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UserspaceError {
    /// A required field was empty or omitted.
    MissingField,
    /// A bounded field exceeded its documented maximum length.
    FieldTooLong,
    /// A stable label contained a disallowed character.
    InvalidLabel,
    /// Unknown feature, flag, right, or option bits were supplied.
    ReservedBits,
    /// Example descriptor, step, or plan metadata failed validation.
    InvalidExample,
    /// Requested example was not registered.
    UnknownExample,
    /// Agent descriptor or run request metadata failed validation.
    InvalidAgent,
    /// Requested agent was not registered.
    AgentNotFound,
    /// Application descriptor or launch plan metadata failed validation.
    InvalidApp,
    /// Requested application was not registered.
    AppNotFound,
    /// Fixture descriptor or payload metadata failed validation.
    InvalidFixture,
    /// Requested fixture was not registered.
    FixtureNotFound,
    /// Syscall demonstration metadata failed validation.
    InvalidSyscall,
    /// Caller lacks required userspace authority.
    AccessDenied,
    /// Audit evidence is required but not authorized or available.
    AuditRequired,
    /// Operation attempted to mutate a sealed catalog or registry.
    Sealed,
    /// Fixed-capacity collection is full.
    CapacityExceeded,
    /// Duplicate entry was supplied.
    Duplicate,
    /// State machine transition is not allowed.
    InvalidState,
    /// Trace context was malformed.
    InvalidTrace,
    /// Redaction state is incompatible with data classification.
    InvalidRedaction,
    /// Sensitive content would be exposed without redaction.
    SensitiveData,
    /// Internal invariant failed.
    Internal,
}

impl UserspaceError {
    /// Stable reason label for diagnostics and tests.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::MissingField => "missing_field",
            Self::FieldTooLong => "field_too_long",
            Self::InvalidLabel => "invalid_label",
            Self::ReservedBits => "reserved_bits",
            Self::InvalidExample => "invalid_example",
            Self::UnknownExample => "unknown_example",
            Self::InvalidAgent => "invalid_agent",
            Self::AgentNotFound => "agent_not_found",
            Self::InvalidApp => "invalid_app",
            Self::AppNotFound => "app_not_found",
            Self::InvalidFixture => "invalid_fixture",
            Self::FixtureNotFound => "fixture_not_found",
            Self::InvalidSyscall => "invalid_syscall",
            Self::AccessDenied => "access_denied",
            Self::AuditRequired => "audit_required",
            Self::Sealed => "sealed",
            Self::CapacityExceeded => "capacity_exceeded",
            Self::Duplicate => "duplicate",
            Self::InvalidState => "invalid_state",
            Self::InvalidTrace => "invalid_trace",
            Self::InvalidRedaction => "invalid_redaction",
            Self::SensitiveData => "sensitive_data",
            Self::Internal => "internal",
        }
    }

    /// Returns `true` when this error represents a fail-closed trust boundary.
    pub const fn is_security_relevant(self) -> bool {
        matches!(
            self,
            Self::ReservedBits
                | Self::InvalidExample
                | Self::InvalidAgent
                | Self::InvalidApp
                | Self::InvalidFixture
                | Self::InvalidSyscall
                | Self::AccessDenied
                | Self::AuditRequired
                | Self::Sealed
                | Self::InvalidTrace
                | Self::InvalidRedaction
                | Self::SensitiveData
        )
    }
}

/// Data sensitivity classification for userspace manifests, fixtures, and output.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum DataClass {
    /// Public metadata or content.
    Public = 0,
    /// Operational metadata suitable for trusted operators.
    Operational = 1,
    /// Sensitive data requiring redaction before broad export.
    Sensitive = 2,
    /// Secret data that must not be exported raw.
    Secret = 3,
}

impl DataClass {
    /// Returns `true` when data with this class must be redacted before export.
    pub const fn requires_redaction(self) -> bool {
        matches!(self, Self::Sensitive | Self::Secret)
    }

    /// Stable data class label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Operational => "operational",
            Self::Sensitive => "sensitive",
            Self::Secret => "secret",
        }
    }
}

/// Redaction state applied to userspace manifests, fixtures, and outputs.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RedactionState {
    /// Public fields only.
    Public = 0,
    /// Operational metadata only.
    Operational = 1,
    /// Sensitive fields were redacted.
    SensitiveRedacted = 2,
    /// Secret fields were redacted.
    SecretRedacted = 3,
    /// Sensitive fields are present and must not be exported broadly.
    UnredactedSensitive = 4,
}

impl RedactionState {
    /// Stable redaction label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Operational => "operational",
            Self::SensitiveRedacted => "sensitive_redacted",
            Self::SecretRedacted => "secret_redacted",
            Self::UnredactedSensitive => "unredacted_sensitive",
        }
    }
}

/// Stable trace context copied from runtime or protocol layers when present.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceContext {
    /// Trace identifier shared across component boundaries.
    pub trace_id: u64,
    /// Current span identifier.
    pub span_id: u64,
    /// Parent span identifier.
    pub parent_span_id: u64,
    /// Trace flags.
    pub flags: u32,
}

impl TraceContext {
    /// Empty trace context used when no trace is available.
    pub const EMPTY: Self = Self {
        trace_id: 0,
        span_id: 0,
        parent_span_id: 0,
        flags: 0,
    };

    /// Creates a root trace context for a userspace demo.
    pub const fn root(trace_id: u64, span_id: u64) -> Self {
        Self {
            trace_id,
            span_id,
            parent_span_id: 0,
            flags: TRACE_FLAG_SAMPLED | TRACE_FLAG_USERSPACE_BOUNDARY,
        }
    }

    /// Creates a child trace context preserving trace flags.
    pub const fn child(self, span_id: u64) -> Self {
        Self {
            trace_id: self.trace_id,
            span_id,
            parent_span_id: self.span_id,
            flags: self.flags,
        }
    }

    /// Sets trace flags.
    pub const fn with_flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    /// Returns `true` when both trace and span identifiers are present.
    pub const fn is_present(self) -> bool {
        self.trace_id != 0 && self.span_id != 0
    }

    /// Validates trace metadata.
    pub const fn validate(self) -> UserspaceResult<()> {
        if self.flags & !TRACE_KNOWN_FLAGS != 0 {
            return Err(UserspaceError::ReservedBits);
        }
        if self.trace_id == 0 && self.span_id == 0 && self.parent_span_id == 0 {
            return Ok(());
        }
        if self.trace_id == 0 || self.span_id == 0 {
            return Err(UserspaceError::InvalidTrace);
        }
        if self.parent_span_id != 0 && self.parent_span_id == self.span_id {
            return Err(UserspaceError::InvalidTrace);
        }
        Ok(())
    }
}

/// Userspace authority bitmap used for fail-closed demo gates.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct UserspaceRights(pub u64);

impl UserspaceRights {
    /// No authority.
    pub const NONE: Self = Self(0);
    /// Inspect public userspace metadata.
    pub const READ: Self = Self(USERSPACE_RIGHT_READ);
    /// Run examples.
    pub const RUN_EXAMPLE: Self = Self(USERSPACE_RIGHT_RUN_EXAMPLE);
    /// Run agents.
    pub const RUN_AGENT: Self = Self(USERSPACE_RIGHT_RUN_AGENT);
    /// Launch applications.
    pub const LAUNCH_APP: Self = Self(USERSPACE_RIGHT_LAUNCH_APP);
    /// Use cognition demonstrations.
    pub const COGNITION: Self = Self(USERSPACE_RIGHT_COGNITION);
    /// Exercise memory demonstration paths.
    pub const MEMORY: Self = Self(USERSPACE_RIGHT_MEMORY);
    /// Read fixtures.
    pub const FIXTURE_READ: Self = Self(USERSPACE_RIGHT_FIXTURE_READ);
    /// Modify fixtures.
    pub const FIXTURE_WRITE: Self = Self(USERSPACE_RIGHT_FIXTURE_WRITE);
    /// Verify audit evidence.
    pub const AUDIT_VERIFY: Self = Self(USERSPACE_RIGHT_AUDIT_VERIFY);
    /// Propagate trace context.
    pub const TRACE: Self = Self(USERSPACE_RIGHT_TRACE);
    /// Administrative userspace authority.
    pub const ADMIN: Self = Self(USERSPACE_RIGHT_ADMIN);
    /// Full authority for host-mode administrative tests.
    pub const ADMINISTRATOR: Self = Self(USERSPACE_KNOWN_RIGHTS);

    /// Creates rights from raw bits after rejecting unknown bits.
    pub const fn from_bits(bits: u64) -> UserspaceResult<Self> {
        if bits & !USERSPACE_KNOWN_RIGHTS != 0 {
            Err(UserspaceError::ReservedBits)
        } else {
            Ok(Self(bits))
        }
    }

    /// Returns raw rights bits.
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Returns `true` when all required rights are present.
    pub const fn contains(self, required: Self) -> bool {
        self.0 & required.0 == required.0
    }

    /// Combines two rights sets.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Validates reserved bits.
    pub const fn validate(self) -> UserspaceResult<()> {
        if self.0 & !USERSPACE_KNOWN_RIGHTS != 0 {
            Err(UserspaceError::ReservedBits)
        } else {
            Ok(())
        }
    }

    /// Fails closed when required rights are absent.
    pub const fn require(self, required: Self) -> UserspaceResult<()> {
        if self.0 & !USERSPACE_KNOWN_RIGHTS != 0 || required.0 & !USERSPACE_KNOWN_RIGHTS != 0 {
            return Err(UserspaceError::ReservedBits);
        }
        if self.contains(required) {
            Ok(())
        } else {
            Err(UserspaceError::AccessDenied)
        }
    }
}

/// MVK syscall demonstration numbers mirrored from the draft syscall reference.
#[repr(u16)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UserspaceSyscall {
    /// Query kernel and ABI information.
    SysInfo = 0x0000,
    /// Cooperatively yield.
    SysYield = 0x0001,
    /// Invoke mock cognition inference.
    SysInfer = 0x0400,
    /// Verify an audit range.
    SysAuditVerify = 0x0602,
}

impl UserspaceSyscall {
    /// Converts a raw syscall number to a known MVK demo syscall.
    pub const fn from_raw(raw: u16) -> Option<Self> {
        match raw {
            0x0000 => Some(Self::SysInfo),
            0x0001 => Some(Self::SysYield),
            0x0400 => Some(Self::SysInfer),
            0x0602 => Some(Self::SysAuditVerify),
            _ => None,
        }
    }

    /// Returns the raw syscall number.
    pub const fn raw(self) -> u16 {
        self as u16
    }

    /// Stable syscall label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::SysInfo => "sys_info",
            Self::SysYield => "sys_yield",
            Self::SysInfer => "sys_infer",
            Self::SysAuditVerify => "sys_audit_verify",
        }
    }

    /// Rights required before a userspace demo may plan this syscall.
    pub const fn required_rights(self) -> UserspaceRights {
        match self {
            Self::SysInfo | Self::SysYield => UserspaceRights::RUN_EXAMPLE,
            Self::SysInfer => UserspaceRights(
                USERSPACE_RIGHT_RUN_EXAMPLE
                    | USERSPACE_RIGHT_COGNITION
                    | USERSPACE_RIGHT_AUDIT_VERIFY,
            ),
            Self::SysAuditVerify => {
                UserspaceRights(USERSPACE_RIGHT_RUN_EXAMPLE | USERSPACE_RIGHT_AUDIT_VERIFY)
            }
        }
    }

    /// Returns `true` when the syscall is audit-relevant for MVK evidence.
    pub const fn requires_audit(self) -> bool {
        matches!(self, Self::SysInfer | Self::SysAuditVerify)
    }
}

/// Implementation maturity marker for generated repository metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentStatus {
    /// API is present as a draft skeleton.
    Draft,
    /// API is implemented enough for host-mode experimentation.
    Experimental,
    /// API is compatible and stable.
    Stable,
}

/// Stable component identity record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentInfo {
    /// Repository name.
    pub repository: &'static str,
    /// Crate version.
    pub version: &'static str,
    /// Current implementation status.
    pub status: ComponentStatus,
}

/// Returns stable component identity metadata.
pub const fn component_info() -> ComponentInfo {
    ComponentInfo {
        repository: REPOSITORY,
        version: VERSION,
        status: ComponentStatus::Experimental,
    }
}

/// Returns the repository name.
pub const fn repository_name() -> &'static str {
    REPOSITORY
}

/// Returns public module names.
pub fn module_names() -> &'static [&'static str] {
    MODULES
}

/// Compact root view of the userspace crate contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UserspaceCatalog {
    /// Repository name.
    pub repository: &'static str,
    /// Crate version.
    pub version: &'static str,
    /// Feature bitmap.
    pub features: u64,
    /// Rights bitmap recognized by this crate version.
    pub rights: u64,
    /// Examples schema version.
    pub examples_schema: &'static str,
    /// Agents schema version.
    pub agents_schema: &'static str,
    /// Apps schema version.
    pub apps_schema: &'static str,
    /// Fixtures schema version.
    pub fixtures_schema: &'static str,
}

impl UserspaceCatalog {
    /// Current userspace catalog.
    pub const CURRENT: Self = Self {
        repository: REPOSITORY,
        version: VERSION,
        features: USERSPACE_KNOWN_FEATURES,
        rights: USERSPACE_KNOWN_RIGHTS,
        examples_schema: EXAMPLES_SCHEMA_VERSION,
        agents_schema: AGENTS_SCHEMA_VERSION,
        apps_schema: APPS_SCHEMA_VERSION,
        fixtures_schema: FIXTURES_SCHEMA_VERSION,
    };

    /// Validates catalog metadata.
    pub const fn validate(self) -> UserspaceResult<()> {
        if self.repository.is_empty()
            || self.version.is_empty()
            || self.examples_schema.is_empty()
            || self.agents_schema.is_empty()
            || self.apps_schema.is_empty()
            || self.fixtures_schema.is_empty()
        {
            return Err(UserspaceError::MissingField);
        }
        if self.features & !USERSPACE_KNOWN_FEATURES != 0
            || self.rights & !USERSPACE_KNOWN_RIGHTS != 0
        {
            return Err(UserspaceError::ReservedBits);
        }
        Ok(())
    }
}

/// Current userspace catalog.
pub const USERSPACE_CATALOG: UserspaceCatalog = UserspaceCatalog::CURRENT;

/// Returns the current userspace catalog.
pub const fn userspace_catalog() -> UserspaceCatalog {
    UserspaceCatalog::CURRENT
}

/// Validates redaction state for a data class.
pub const fn validate_redaction(
    data_class: DataClass,
    redaction: RedactionState,
) -> UserspaceResult<()> {
    match data_class {
        DataClass::Public => {
            if matches!(redaction, RedactionState::Public) {
                Ok(())
            } else {
                Err(UserspaceError::InvalidRedaction)
            }
        }
        DataClass::Operational => {
            if matches!(redaction, RedactionState::Operational) {
                Ok(())
            } else {
                Err(UserspaceError::InvalidRedaction)
            }
        }
        DataClass::Sensitive => {
            if matches!(
                redaction,
                RedactionState::SensitiveRedacted | RedactionState::SecretRedacted
            ) {
                Ok(())
            } else {
                Err(UserspaceError::InvalidRedaction)
            }
        }
        DataClass::Secret => {
            if matches!(redaction, RedactionState::SecretRedacted) {
                Ok(())
            } else {
                Err(UserspaceError::InvalidRedaction)
            }
        }
    }
}

/// Validates a stable userspace label.
pub fn validate_userspace_label(label: &str, max_len: usize) -> UserspaceResult<()> {
    if label.is_empty() {
        return Err(UserspaceError::MissingField);
    }
    if label.len() > max_len {
        return Err(UserspaceError::FieldTooLong);
    }
    if !label.bytes().all(|byte| {
        byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'-' | b'.' | b'/' | b'@')
    }) {
        return Err(UserspaceError::InvalidLabel);
    }
    Ok(())
}
