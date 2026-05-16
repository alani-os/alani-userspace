//! Userspace agent manifest and run-record boundary.
//!
//! Agents are host-mode demonstrations of runtime and cognition behavior. This
//! module validates manifests and produces side-effect-free run records that a
//! real runtime can later map onto stable sibling APIs.

use crate::{
    validate_redaction, validate_userspace_label, DataClass, RedactionState, TraceContext,
    UserspaceError, UserspaceResult, UserspaceRights,
};

/// Agent descriptor schema version.
pub const AGENTS_SCHEMA_VERSION: &str = "alani-userspace.agents.v1";
/// Maximum stable agent name length.
pub const MAX_AGENT_NAME_LEN: usize = 64;
/// Maximum prompt length accepted by the skeleton.
pub const MAX_AGENT_PROMPT_LEN: usize = 1024;
/// Maximum runtime input length.
pub const MAX_AGENT_INPUT_LEN: usize = 2048;
/// Maximum host-mode output length.
pub const MAX_AGENT_OUTPUT_LEN: usize = 4096;
/// Default agent registry capacity.
pub const MAX_AGENTS: usize = 32;

/// Userspace agent family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgentKind {
    /// Minimal hello-agent demonstration.
    Hello,
    /// Cognition inference demonstration.
    Cognition,
    /// Memory query or sample demonstration.
    Memory,
    /// Audit verification demonstration.
    Audit,
    /// End-to-end integration agent.
    Integration,
}

/// Agent run state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgentState {
    /// Agent has been declared but not checked.
    Declared,
    /// Agent is ready for host-mode execution.
    Ready,
    /// Agent is running.
    Running,
    /// Agent completed successfully.
    Completed,
    /// Agent failed.
    Failed,
    /// Agent was denied before execution.
    Denied,
}

/// Stable agent manifest descriptor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AgentDescriptor<'a> {
    /// Stable agent name.
    pub name: &'a str,
    /// Agent schema version.
    pub schema: &'static str,
    /// Agent family.
    pub kind: AgentKind,
    /// Entrypoint label or path.
    pub entrypoint: &'a str,
    /// Prompt or behavior summary.
    pub prompt: &'a str,
    /// Rights required to run the agent.
    pub required_rights: UserspaceRights,
    /// Whether run records must be audit-verifiable.
    pub requires_audit: bool,
    /// Data class for prompt and output metadata.
    pub data_class: DataClass,
    /// Redaction state for prompt and output metadata.
    pub redaction: RedactionState,
    /// Trace context attached to the manifest.
    pub trace: TraceContext,
}

impl<'a> AgentDescriptor<'a> {
    /// Creates an agent descriptor.
    pub const fn new(
        name: &'a str,
        kind: AgentKind,
        entrypoint: &'a str,
        required_rights: UserspaceRights,
    ) -> Self {
        Self {
            name,
            schema: AGENTS_SCHEMA_VERSION,
            kind,
            entrypoint,
            prompt: "",
            required_rights,
            requires_audit: false,
            data_class: DataClass::Operational,
            redaction: RedactionState::Operational,
            trace: TraceContext::EMPTY,
        }
    }

    /// Adds a prompt or behavior summary.
    pub const fn with_prompt(mut self, prompt: &'a str) -> Self {
        self.prompt = prompt;
        self
    }

    /// Marks the agent as audit-required.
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

    /// Validates agent descriptor metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        validate_userspace_label(self.name, MAX_AGENT_NAME_LEN)
            .map_err(|_| UserspaceError::InvalidAgent)?;
        validate_userspace_label(self.entrypoint, MAX_AGENT_NAME_LEN)
            .map_err(|_| UserspaceError::InvalidAgent)?;
        if self.schema.is_empty() {
            return Err(UserspaceError::InvalidAgent);
        }
        if self.prompt.len() > MAX_AGENT_PROMPT_LEN {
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

/// Agent run request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AgentRunRequest<'a> {
    /// Agent to run.
    pub descriptor: AgentDescriptor<'a>,
    /// Input payload.
    pub input: &'a str,
    /// Host-mode budget in ticks.
    pub budget_ticks: u64,
    /// Trace context for the run.
    pub trace: TraceContext,
}

impl<'a> AgentRunRequest<'a> {
    /// Creates an agent run request.
    pub const fn new(
        descriptor: AgentDescriptor<'a>,
        input: &'a str,
        budget_ticks: u64,
        trace: TraceContext,
    ) -> Self {
        Self {
            descriptor,
            input,
            budget_ticks,
            trace,
        }
    }

    /// Validates the run request.
    pub fn validate(self) -> UserspaceResult<()> {
        self.descriptor.validate()?;
        if self.input.len() > MAX_AGENT_INPUT_LEN {
            return Err(UserspaceError::FieldTooLong);
        }
        if self.budget_ticks == 0 {
            return Err(UserspaceError::InvalidAgent);
        }
        self.trace.validate()
    }
}

/// Agent run record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AgentRunRecord<'a> {
    /// Agent name.
    pub agent: &'a str,
    /// Run state.
    pub state: AgentState,
    /// Output body.
    pub output: &'a str,
    /// Data class for output.
    pub data_class: DataClass,
    /// Redaction state for output.
    pub redaction: RedactionState,
    /// Trace context for the output.
    pub trace: TraceContext,
}

impl<'a> AgentRunRecord<'a> {
    /// Creates an agent run record.
    pub const fn new(
        agent: &'a str,
        state: AgentState,
        output: &'a str,
        data_class: DataClass,
        redaction: RedactionState,
        trace: TraceContext,
    ) -> Self {
        Self {
            agent,
            state,
            output,
            data_class,
            redaction,
            trace,
        }
    }

    /// Validates run-record metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        validate_userspace_label(self.agent, MAX_AGENT_NAME_LEN)?;
        if self.output.len() > MAX_AGENT_OUTPUT_LEN {
            return Err(UserspaceError::FieldTooLong);
        }
        if self.data_class.requires_redaction()
            && matches!(self.redaction, RedactionState::UnredactedSensitive)
        {
            return Err(UserspaceError::SensitiveData);
        }
        validate_redaction(self.data_class, self.redaction)?;
        self.trace.validate()
    }
}

/// Fixed-capacity agent registry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentRegistry<'a, const N: usize> {
    entries: [Option<AgentDescriptor<'a>>; N],
    len: usize,
    sealed: bool,
}

impl<'a, const N: usize> AgentRegistry<'a, N> {
    /// Creates an empty agent registry.
    pub const fn new() -> Self {
        Self {
            entries: [None; N],
            len: 0,
            sealed: false,
        }
    }

    /// Returns the number of registered agents.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when no agents are registered.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Prevents further registrations.
    pub fn seal(&mut self) {
        self.sealed = true;
    }

    /// Registers an agent descriptor.
    pub fn register(&mut self, descriptor: AgentDescriptor<'a>) -> UserspaceResult<()> {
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

    /// Finds an agent descriptor by name.
    pub fn find(&self, name: &str) -> UserspaceResult<AgentDescriptor<'a>> {
        validate_userspace_label(name, MAX_AGENT_NAME_LEN)?;
        for descriptor in self.entries.iter().take(self.len).flatten() {
            if descriptor.name == name {
                return Ok(*descriptor);
            }
        }
        Err(UserspaceError::AgentNotFound)
    }

    /// Validates a run request and returns a host-mode completion record.
    pub fn run_declared(
        &self,
        caller: UserspaceRights,
        request: AgentRunRequest<'a>,
        audit_ready: bool,
    ) -> UserspaceResult<AgentRunRecord<'a>> {
        request.validate()?;
        let descriptor = self.find(request.descriptor.name)?;
        caller.validate()?;
        caller.require(descriptor.required_rights)?;
        if descriptor.requires_audit
            && (!audit_ready || !caller.contains(UserspaceRights::AUDIT_VERIFY))
        {
            return Err(UserspaceError::AuditRequired);
        }
        let output = if descriptor.kind == AgentKind::Hello {
            "hello from alani userspace"
        } else {
            ""
        };
        let record = AgentRunRecord::new(
            descriptor.name,
            AgentState::Completed,
            output,
            descriptor.data_class,
            descriptor.redaction,
            request.trace,
        );
        record.validate()?;
        Ok(record)
    }
}

impl<'a, const N: usize> Default for AgentRegistry<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the built-in hello-agent manifest used by MVK smoke tests.
pub const fn hello_agent_manifest<'a>(trace: TraceContext) -> AgentDescriptor<'a> {
    AgentDescriptor::new(
        "hello.agent",
        AgentKind::Hello,
        "agents/hello",
        UserspaceRights(
            crate::USERSPACE_RIGHT_RUN_AGENT
                | crate::USERSPACE_RIGHT_RUN_EXAMPLE
                | crate::USERSPACE_RIGHT_TRACE,
        ),
    )
    .with_prompt("Emit a deterministic hello message.")
    .with_trace(trace)
}
