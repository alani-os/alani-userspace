//! Reusable userspace fixture boundary.
//!
//! Fixtures provide host-mode manifest, prompt, request, and audit-proof data
//! without depending on sibling repository layouts. Payloads are borrowed and
//! length-bounded so the crate remains `no_std` friendly.

use crate::{
    validate_redaction, validate_userspace_label, DataClass, RedactionState, TraceContext,
    UserspaceError, UserspaceResult, UserspaceRights,
};

/// Fixture descriptor schema version.
pub const FIXTURES_SCHEMA_VERSION: &str = "alani-userspace.fixtures.v1";
/// Maximum fixture label length.
pub const MAX_FIXTURE_LABEL_LEN: usize = 96;
/// Maximum fixture payload length.
pub const MAX_FIXTURE_PAYLOAD_LEN: usize = 4096;
/// Default fixture catalog capacity.
pub const MAX_FIXTURES: usize = 64;

/// Fixture family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixtureKind {
    /// Runtime or app manifest sample.
    Manifest,
    /// Agent prompt sample.
    Prompt,
    /// Memory demo sample.
    MemorySample,
    /// Cognition inference request sample.
    CognitionRequest,
    /// Audit proof or proof-request sample.
    AuditProof,
    /// Protocol envelope sample.
    ProtocolEnvelope,
}

/// Fixture descriptor metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixtureDescriptor<'a> {
    /// Stable fixture name.
    pub name: &'a str,
    /// Fixture schema version.
    pub schema: &'static str,
    /// Fixture family.
    pub kind: FixtureKind,
    /// Declared payload length.
    pub payload_len: usize,
    /// Whether this fixture may be overwritten.
    pub immutable: bool,
    /// Rights required to read the fixture.
    pub required_rights: UserspaceRights,
    /// Data class for the payload.
    pub data_class: DataClass,
    /// Redaction state for the payload.
    pub redaction: RedactionState,
    /// Trace context for the fixture.
    pub trace: TraceContext,
}

impl<'a> FixtureDescriptor<'a> {
    /// Creates a fixture descriptor.
    pub const fn new(name: &'a str, kind: FixtureKind, payload_len: usize) -> Self {
        Self {
            name,
            schema: FIXTURES_SCHEMA_VERSION,
            kind,
            payload_len,
            immutable: true,
            required_rights: UserspaceRights::FIXTURE_READ,
            data_class: DataClass::Operational,
            redaction: RedactionState::Operational,
            trace: TraceContext::EMPTY,
        }
    }

    /// Marks the fixture mutable.
    pub const fn mutable(mut self) -> Self {
        self.immutable = false;
        self
    }

    /// Overrides rights required to read the fixture.
    pub const fn with_rights(mut self, rights: UserspaceRights) -> Self {
        self.required_rights = rights;
        self
    }

    /// Overrides classification and redaction metadata.
    pub const fn with_data(mut self, data_class: DataClass, redaction: RedactionState) -> Self {
        self.data_class = data_class;
        self.redaction = redaction;
        self
    }

    /// Attaches trace metadata.
    pub const fn with_trace(mut self, trace: TraceContext) -> Self {
        self.trace = trace;
        self
    }

    /// Validates fixture descriptor metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        validate_userspace_label(self.name, MAX_FIXTURE_LABEL_LEN)
            .map_err(|_| UserspaceError::InvalidFixture)?;
        if self.schema.is_empty() {
            return Err(UserspaceError::InvalidFixture);
        }
        if self.payload_len == 0 || self.payload_len > MAX_FIXTURE_PAYLOAD_LEN {
            return Err(UserspaceError::InvalidFixture);
        }
        self.required_rights.validate()?;
        if self.data_class.requires_redaction()
            && matches!(self.redaction, RedactionState::UnredactedSensitive)
        {
            return Err(UserspaceError::SensitiveData);
        }
        validate_redaction(self.data_class, self.redaction)?;
        self.trace.validate()
    }
}

/// Borrowed fixture payload record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixtureRecord<'a> {
    /// Fixture descriptor.
    pub descriptor: FixtureDescriptor<'a>,
    /// Borrowed fixture payload.
    pub payload: &'a [u8],
}

impl<'a> FixtureRecord<'a> {
    /// Creates a fixture record.
    pub const fn new(descriptor: FixtureDescriptor<'a>, payload: &'a [u8]) -> Self {
        Self {
            descriptor,
            payload,
        }
    }

    /// Validates fixture payload and metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        self.descriptor.validate()?;
        if self.payload.is_empty() || self.payload.len() > MAX_FIXTURE_PAYLOAD_LEN {
            return Err(UserspaceError::InvalidFixture);
        }
        if self.payload.len() != self.descriptor.payload_len {
            return Err(UserspaceError::InvalidFixture);
        }
        Ok(())
    }
}

/// Fixed-capacity fixture catalog.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FixtureCatalog<'a, const N: usize> {
    entries: [Option<FixtureRecord<'a>>; N],
    len: usize,
    sealed: bool,
}

impl<'a, const N: usize> FixtureCatalog<'a, N> {
    /// Creates an empty fixture catalog.
    pub const fn new() -> Self {
        Self {
            entries: [None; N],
            len: 0,
            sealed: false,
        }
    }

    /// Returns the number of registered fixtures.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when no fixtures are registered.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Prevents further fixture registration.
    pub fn seal(&mut self) {
        self.sealed = true;
    }

    /// Registers a fixture record.
    pub fn register(&mut self, record: FixtureRecord<'a>) -> UserspaceResult<()> {
        if self.sealed {
            return Err(UserspaceError::Sealed);
        }
        record.validate()?;
        if self.find(record.descriptor.name).is_ok() {
            return Err(UserspaceError::Duplicate);
        }
        if self.len >= N {
            return Err(UserspaceError::CapacityExceeded);
        }
        self.entries[self.len] = Some(record);
        self.len += 1;
        Ok(())
    }

    /// Finds a fixture by name.
    pub fn find(&self, name: &str) -> UserspaceResult<FixtureRecord<'a>> {
        validate_userspace_label(name, MAX_FIXTURE_LABEL_LEN)?;
        for record in self.entries.iter().take(self.len).flatten() {
            if record.descriptor.name == name {
                return Ok(*record);
            }
        }
        Err(UserspaceError::FixtureNotFound)
    }

    /// Reads a fixture after checking caller authority.
    pub fn read(&self, name: &str, caller: UserspaceRights) -> UserspaceResult<FixtureRecord<'a>> {
        let record = self.find(name)?;
        caller.validate()?;
        caller.require(record.descriptor.required_rights)?;
        Ok(record)
    }
}

impl<'a, const N: usize> Default for FixtureCatalog<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Built-in cognition request fixture.
pub fn cognition_fixture<'a>(trace: TraceContext) -> FixtureRecord<'a> {
    const PAYLOAD: &[u8] = br#"{"model":"mock","prompt":"hello alani","budget_ticks":10}"#;
    let descriptor = FixtureDescriptor::new(
        "fixtures/cognition.request",
        FixtureKind::CognitionRequest,
        PAYLOAD.len(),
    )
    .with_rights(UserspaceRights(
        crate::USERSPACE_RIGHT_FIXTURE_READ | crate::USERSPACE_RIGHT_COGNITION,
    ))
    .with_trace(trace);
    FixtureRecord::new(descriptor, PAYLOAD)
}

/// Built-in audit verification fixture.
pub fn audit_fixture<'a>(trace: TraceContext) -> FixtureRecord<'a> {
    const PAYLOAD: &[u8] = br#"{"range_start":0,"range_end":1,"expected":"mock-proof"}"#;
    let descriptor = FixtureDescriptor::new(
        "fixtures/audit.verify",
        FixtureKind::AuditProof,
        PAYLOAD.len(),
    )
    .with_rights(UserspaceRights(
        crate::USERSPACE_RIGHT_FIXTURE_READ | crate::USERSPACE_RIGHT_AUDIT_VERIFY,
    ))
    .with_trace(trace);
    FixtureRecord::new(descriptor, PAYLOAD)
}
