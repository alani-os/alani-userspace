//! Userspace example and MVK demonstration planning boundary.
//!
//! Example plans describe safe host-mode demonstrations without issuing real
//! syscalls. Each step carries its required rights, audit requirement, trace,
//! and redaction metadata so runtime integrations can validate before dispatch.

use crate::{
    validate_redaction, validate_userspace_label, DataClass, RedactionState, TraceContext,
    UserspaceError, UserspaceResult, UserspaceRights, UserspaceSyscall,
};

/// Example descriptor schema version.
pub const EXAMPLES_SCHEMA_VERSION: &str = "alani-userspace.examples.v1";
/// Maximum example name length.
pub const MAX_EXAMPLE_NAME_LEN: usize = 64;
/// Maximum example description length.
pub const MAX_EXAMPLE_DESCRIPTION_LEN: usize = 256;
/// Maximum steps in a host-mode example plan.
pub const MAX_EXAMPLE_STEPS: usize = 16;
/// Default example registry capacity.
pub const MAX_EXAMPLES: usize = 32;

/// Example family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExampleKind {
    /// Hello-agent path used by early demos.
    HelloAgent,
    /// Memory demonstration path.
    MemoryDemo,
    /// Cognition inference demonstration path.
    CognitionDemo,
    /// Audit verification demonstration path.
    AuditDemo,
    /// End-to-end MVK integration demonstration.
    Integration,
}

/// Example lifecycle status.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExampleStatus {
    /// Example has been declared but not validated.
    Draft,
    /// Example is ready for host-mode tests.
    Ready,
    /// Example is retained for compatibility only.
    Deprecated,
}

/// Example plan step family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExampleStepKind {
    /// Plan a syscall request.
    Syscall,
    /// Spawn a userspace agent.
    SpawnAgent,
    /// Launch a userspace application.
    LaunchApp,
    /// Load a fixture.
    LoadFixture,
    /// Observe trace or diagnostic output.
    Observe,
    /// Verify audit evidence.
    VerifyAudit,
}

/// Stable example descriptor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExampleDescriptor<'a> {
    /// Stable example name.
    pub name: &'a str,
    /// Example schema version.
    pub schema: &'static str,
    /// Example family.
    pub kind: ExampleKind,
    /// Human-readable summary.
    pub description: &'a str,
    /// Rights required to run the example.
    pub required_rights: UserspaceRights,
    /// Whether the example must preserve audit evidence.
    pub requires_audit: bool,
    /// Example status.
    pub status: ExampleStatus,
    /// Data class for example metadata.
    pub data_class: DataClass,
    /// Redaction state for example metadata.
    pub redaction: RedactionState,
    /// Trace context attached to the example.
    pub trace: TraceContext,
}

impl<'a> ExampleDescriptor<'a> {
    /// Creates an example descriptor.
    pub const fn new(name: &'a str, kind: ExampleKind, required_rights: UserspaceRights) -> Self {
        Self {
            name,
            schema: EXAMPLES_SCHEMA_VERSION,
            kind,
            description: "",
            required_rights,
            requires_audit: false,
            status: ExampleStatus::Draft,
            data_class: DataClass::Operational,
            redaction: RedactionState::Operational,
            trace: TraceContext::EMPTY,
        }
    }

    /// Adds a description.
    pub const fn with_description(mut self, description: &'a str) -> Self {
        self.description = description;
        self
    }

    /// Marks the example as ready.
    pub const fn ready(mut self) -> Self {
        self.status = ExampleStatus::Ready;
        self
    }

    /// Marks the example as audit-required.
    pub const fn with_audit(mut self) -> Self {
        self.requires_audit = true;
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

    /// Validates example descriptor metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        validate_userspace_label(self.name, MAX_EXAMPLE_NAME_LEN)
            .map_err(|_| UserspaceError::InvalidExample)?;
        if self.schema.is_empty() {
            return Err(UserspaceError::InvalidExample);
        }
        if self.description.len() > MAX_EXAMPLE_DESCRIPTION_LEN {
            return Err(UserspaceError::FieldTooLong);
        }
        self.required_rights.validate()?;
        if self.requires_audit && !self.required_rights.contains(UserspaceRights::AUDIT_VERIFY) {
            return Err(UserspaceError::AuditRequired);
        }
        validate_redaction(self.data_class, self.redaction)?;
        self.trace.validate()
    }
}

/// A single step in a userspace example plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExampleStep<'a> {
    /// Stable step name.
    pub name: &'a str,
    /// Step family.
    pub kind: ExampleStepKind,
    /// Optional syscall demonstrated by this step.
    pub syscall: Option<UserspaceSyscall>,
    /// Rights required to perform this step.
    pub required_rights: UserspaceRights,
    /// Whether this step requires audit evidence.
    pub requires_audit: bool,
    /// Data class for step metadata.
    pub data_class: DataClass,
    /// Redaction state for step metadata.
    pub redaction: RedactionState,
    /// Trace context for this step.
    pub trace: TraceContext,
}

impl<'a> ExampleStep<'a> {
    /// Creates an example step.
    pub const fn new(
        name: &'a str,
        kind: ExampleStepKind,
        required_rights: UserspaceRights,
    ) -> Self {
        Self {
            name,
            kind,
            syscall: None,
            required_rights,
            requires_audit: false,
            data_class: DataClass::Operational,
            redaction: RedactionState::Operational,
            trace: TraceContext::EMPTY,
        }
    }

    /// Creates a syscall demonstration step.
    pub const fn syscall(name: &'a str, syscall: UserspaceSyscall) -> Self {
        Self {
            name,
            kind: ExampleStepKind::Syscall,
            syscall: Some(syscall),
            required_rights: syscall.required_rights(),
            requires_audit: syscall.requires_audit(),
            data_class: DataClass::Operational,
            redaction: RedactionState::Operational,
            trace: TraceContext::EMPTY,
        }
    }

    /// Attaches trace metadata.
    pub const fn with_trace(mut self, trace: TraceContext) -> Self {
        self.trace = trace;
        self
    }

    /// Overrides classification and redaction metadata.
    pub const fn with_data(mut self, data_class: DataClass, redaction: RedactionState) -> Self {
        self.data_class = data_class;
        self.redaction = redaction;
        self
    }

    /// Validates step metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        validate_userspace_label(self.name, MAX_EXAMPLE_NAME_LEN)
            .map_err(|_| UserspaceError::InvalidExample)?;
        self.required_rights.validate()?;
        if self.kind == ExampleStepKind::Syscall && self.syscall.is_none() {
            return Err(UserspaceError::InvalidSyscall);
        }
        if self.kind != ExampleStepKind::Syscall && self.syscall.is_some() {
            return Err(UserspaceError::InvalidExample);
        }
        if self.requires_audit && !self.required_rights.contains(UserspaceRights::AUDIT_VERIFY) {
            return Err(UserspaceError::AuditRequired);
        }
        validate_redaction(self.data_class, self.redaction)?;
        self.trace.validate()
    }
}

/// Fixed-capacity userspace example plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExamplePlan<'a, const N: usize> {
    /// Example descriptor.
    pub descriptor: ExampleDescriptor<'a>,
    steps: [Option<ExampleStep<'a>>; N],
    len: usize,
}

impl<'a, const N: usize> ExamplePlan<'a, N> {
    /// Creates an empty example plan.
    pub fn new(descriptor: ExampleDescriptor<'a>) -> UserspaceResult<Self> {
        descriptor.validate()?;
        Ok(Self {
            descriptor,
            steps: [None; N],
            len: 0,
        })
    }

    /// Returns the number of steps in the plan.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the plan contains no steps.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a step by index.
    pub fn step(&self, index: usize) -> Option<ExampleStep<'a>> {
        if index >= self.len {
            None
        } else {
            self.steps[index]
        }
    }

    /// Adds a step to the plan.
    pub fn push_step(&mut self, step: ExampleStep<'a>) -> UserspaceResult<()> {
        if self.len >= N {
            return Err(UserspaceError::CapacityExceeded);
        }
        step.validate()?;
        self.steps[self.len] = Some(step);
        self.len += 1;
        Ok(())
    }

    /// Validates that a caller can run the plan and every step.
    pub fn authorize(&self, caller: UserspaceRights, audit_ready: bool) -> UserspaceResult<()> {
        caller.validate()?;
        caller.require(self.descriptor.required_rights)?;
        if self.descriptor.requires_audit
            && (!audit_ready || !caller.contains(UserspaceRights::AUDIT_VERIFY))
        {
            return Err(UserspaceError::AuditRequired);
        }
        for step in self.steps.iter().take(self.len).flatten() {
            caller.require(step.required_rights)?;
            if step.requires_audit
                && (!audit_ready || !caller.contains(UserspaceRights::AUDIT_VERIFY))
            {
                return Err(UserspaceError::AuditRequired);
            }
        }
        Ok(())
    }
}

/// Fixed-capacity example registry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExampleRegistry<'a, const N: usize> {
    entries: [Option<ExampleDescriptor<'a>>; N],
    len: usize,
    sealed: bool,
}

impl<'a, const N: usize> ExampleRegistry<'a, N> {
    /// Creates an empty example registry.
    pub const fn new() -> Self {
        Self {
            entries: [None; N],
            len: 0,
            sealed: false,
        }
    }

    /// Returns the number of registered examples.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when no examples are registered.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Prevents further registrations.
    pub fn seal(&mut self) {
        self.sealed = true;
    }

    /// Registers an example descriptor.
    pub fn register(&mut self, descriptor: ExampleDescriptor<'a>) -> UserspaceResult<()> {
        if self.sealed {
            return Err(UserspaceError::Sealed);
        }
        descriptor.validate()?;
        if self.find(descriptor.name).is_ok() {
            return Err(UserspaceError::Duplicate);
        }
        if self.len >= N {
            return Err(UserspaceError::CapacityExceeded);
        }
        self.entries[self.len] = Some(descriptor);
        self.len += 1;
        Ok(())
    }

    /// Finds an example descriptor by name.
    pub fn find(&self, name: &str) -> UserspaceResult<ExampleDescriptor<'a>> {
        validate_userspace_label(name, MAX_EXAMPLE_NAME_LEN)?;
        for descriptor in self.entries.iter().take(self.len).flatten() {
            if descriptor.name == name {
                return Ok(*descriptor);
            }
        }
        Err(UserspaceError::UnknownExample)
    }
}

impl<'a, const N: usize> Default for ExampleRegistry<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Builds the MVK userspace demonstration plan from Doc 19.
pub fn mvk_demonstration_plan<'a>(trace: TraceContext) -> UserspaceResult<ExamplePlan<'a, 8>> {
    let rights = UserspaceRights::RUN_EXAMPLE
        .union(UserspaceRights::RUN_AGENT)
        .union(UserspaceRights::COGNITION)
        .union(UserspaceRights::AUDIT_VERIFY)
        .union(UserspaceRights::TRACE);
    let descriptor = ExampleDescriptor::new("mvk.demo", ExampleKind::Integration, rights)
        .with_description("Run sys_info, sys_yield, mock sys_infer, and audit verification.")
        .with_audit()
        .ready()
        .with_trace(trace);
    let mut plan = ExamplePlan::new(descriptor)?;
    plan.push_step(ExampleStep::syscall("sys.info", UserspaceSyscall::SysInfo).with_trace(trace))?;
    plan.push_step(
        ExampleStep::syscall("sys.yield", UserspaceSyscall::SysYield).with_trace(trace.child(2)),
    )?;
    plan.push_step(
        ExampleStep::new(
            "hello.agent",
            ExampleStepKind::SpawnAgent,
            UserspaceRights::RUN_AGENT,
        )
        .with_trace(trace.child(3)),
    )?;
    plan.push_step(
        ExampleStep::syscall("sys.infer", UserspaceSyscall::SysInfer).with_trace(trace.child(4)),
    )?;
    plan.push_step(
        ExampleStep::syscall("audit.verify", UserspaceSyscall::SysAuditVerify)
            .with_trace(trace.child(5)),
    )?;
    Ok(plan)
}
