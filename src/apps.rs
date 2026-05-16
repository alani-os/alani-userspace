//! Userspace application manifest and launch-plan boundary.
//!
//! Application records describe example binaries and launch requests without
//! depending on runtime private modules. Launch validation is side-effect-free
//! and suitable for host-mode smoke tests.

use crate::{
    validate_redaction, validate_userspace_label, DataClass, RedactionState, TraceContext,
    UserspaceError, UserspaceResult, UserspaceRights,
};

/// Application descriptor schema version.
pub const APPS_SCHEMA_VERSION: &str = "alani-userspace.apps.v1";
/// Maximum application name length.
pub const MAX_APP_NAME_LEN: usize = 64;
/// Maximum entrypoint label length.
pub const MAX_APP_ENTRYPOINT_LEN: usize = 128;
/// Maximum application argument value length.
pub const MAX_APP_ARGUMENT_LEN: usize = 256;
/// Maximum launch output length.
pub const MAX_APP_OUTPUT_LEN: usize = 4096;
/// Default application registry capacity.
pub const MAX_APPS: usize = 32;

/// Userspace application family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppKind {
    /// Command-line demonstration application.
    Cli,
    /// Interactive demo application.
    Demo,
    /// Long-running userspace service.
    Service,
    /// Test harness application.
    TestHarness,
}

/// Application lifecycle state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppState {
    /// Application is declared but not launched.
    Declared,
    /// Application launch was accepted.
    Launched,
    /// Application exited.
    Exited,
    /// Application launch failed.
    Failed,
    /// Application launch was denied by policy.
    Denied,
}

/// Application descriptor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppDescriptor<'a> {
    /// Stable application name.
    pub name: &'a str,
    /// Application schema version.
    pub schema: &'static str,
    /// Application family.
    pub kind: AppKind,
    /// Entrypoint label or path.
    pub entrypoint: &'a str,
    /// Rights required to launch the application.
    pub required_rights: UserspaceRights,
    /// Whether launch records must be audit-verifiable.
    pub requires_audit: bool,
    /// Data class for launch metadata.
    pub data_class: DataClass,
    /// Redaction state for launch metadata.
    pub redaction: RedactionState,
    /// Trace context attached to the descriptor.
    pub trace: TraceContext,
}

impl<'a> AppDescriptor<'a> {
    /// Creates an application descriptor.
    pub const fn new(
        name: &'a str,
        kind: AppKind,
        entrypoint: &'a str,
        required_rights: UserspaceRights,
    ) -> Self {
        Self {
            name,
            schema: APPS_SCHEMA_VERSION,
            kind,
            entrypoint,
            required_rights,
            requires_audit: false,
            data_class: DataClass::Operational,
            redaction: RedactionState::Operational,
            trace: TraceContext::EMPTY,
        }
    }

    /// Marks launch records as audit-required.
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

    /// Validates application descriptor metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        validate_userspace_label(self.name, MAX_APP_NAME_LEN)
            .map_err(|_| UserspaceError::InvalidApp)?;
        validate_userspace_label(self.entrypoint, MAX_APP_ENTRYPOINT_LEN)
            .map_err(|_| UserspaceError::InvalidApp)?;
        if self.schema.is_empty() {
            return Err(UserspaceError::InvalidApp);
        }
        self.required_rights.validate()?;
        if self.requires_audit && !self.required_rights.contains(UserspaceRights::AUDIT_VERIFY) {
            return Err(UserspaceError::AuditRequired);
        }
        validate_redaction(self.data_class, self.redaction)?;
        self.trace.validate()
    }
}

/// Application argument metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppArgument<'a> {
    /// Argument name. Positional arguments use an empty name.
    pub name: &'a str,
    /// Argument value.
    pub value: &'a str,
    /// Data class for the value.
    pub data_class: DataClass,
    /// Redaction state for the value.
    pub redaction: RedactionState,
}

impl<'a> AppArgument<'a> {
    /// Creates a named application argument.
    pub const fn named(name: &'a str, value: &'a str) -> Self {
        Self {
            name,
            value,
            data_class: DataClass::Public,
            redaction: RedactionState::Public,
        }
    }

    /// Creates a positional application argument.
    pub const fn positional(value: &'a str) -> Self {
        Self {
            name: "",
            value,
            data_class: DataClass::Public,
            redaction: RedactionState::Public,
        }
    }

    /// Overrides classification and redaction metadata.
    pub const fn with_data(mut self, data_class: DataClass, redaction: RedactionState) -> Self {
        self.data_class = data_class;
        self.redaction = redaction;
        self
    }

    /// Validates argument metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        if !self.name.is_empty() {
            validate_userspace_label(self.name, MAX_APP_NAME_LEN)?;
        }
        if self.value.len() > MAX_APP_ARGUMENT_LEN {
            return Err(UserspaceError::FieldTooLong);
        }
        validate_redaction(self.data_class, self.redaction)
    }
}

/// Application launch plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppLaunchPlan<'a> {
    /// Application descriptor.
    pub descriptor: AppDescriptor<'a>,
    /// Command-line arguments.
    pub arguments: &'a [AppArgument<'a>],
    /// Environment-like key-value metadata.
    pub environment: &'a [AppArgument<'a>],
    /// Trace context for the launch.
    pub trace: TraceContext,
}

impl<'a> AppLaunchPlan<'a> {
    /// Creates an application launch plan.
    pub const fn new(
        descriptor: AppDescriptor<'a>,
        arguments: &'a [AppArgument<'a>],
        environment: &'a [AppArgument<'a>],
        trace: TraceContext,
    ) -> Self {
        Self {
            descriptor,
            arguments,
            environment,
            trace,
        }
    }

    /// Validates launch-plan metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        self.descriptor.validate()?;
        for argument in self.arguments {
            argument.validate()?;
        }
        for entry in self.environment {
            entry.validate()?;
        }
        self.trace.validate()
    }
}

/// Application instance returned after a launch is accepted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppInstance<'a> {
    /// Application name.
    pub app: &'a str,
    /// Lifecycle state.
    pub state: AppState,
    /// Exit code when known.
    pub exit_code: Option<i32>,
    /// Launch output.
    pub output: &'a str,
    /// Trace context.
    pub trace: TraceContext,
}

impl<'a> AppInstance<'a> {
    /// Creates an application instance.
    pub const fn new(
        app: &'a str,
        state: AppState,
        exit_code: Option<i32>,
        output: &'a str,
        trace: TraceContext,
    ) -> Self {
        Self {
            app,
            state,
            exit_code,
            output,
            trace,
        }
    }

    /// Validates instance metadata.
    pub fn validate(self) -> UserspaceResult<()> {
        validate_userspace_label(self.app, MAX_APP_NAME_LEN)?;
        if self.output.len() > MAX_APP_OUTPUT_LEN {
            return Err(UserspaceError::FieldTooLong);
        }
        self.trace.validate()
    }
}

/// Fixed-capacity application registry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppRegistry<'a, const N: usize> {
    entries: [Option<AppDescriptor<'a>>; N],
    len: usize,
    sealed: bool,
}

impl<'a, const N: usize> AppRegistry<'a, N> {
    /// Creates an empty application registry.
    pub const fn new() -> Self {
        Self {
            entries: [None; N],
            len: 0,
            sealed: false,
        }
    }

    /// Returns the number of registered applications.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when no applications are registered.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Prevents further registrations.
    pub fn seal(&mut self) {
        self.sealed = true;
    }

    /// Registers an application descriptor.
    pub fn register(&mut self, descriptor: AppDescriptor<'a>) -> UserspaceResult<()> {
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

    /// Finds an application descriptor by name.
    pub fn find(&self, name: &str) -> UserspaceResult<AppDescriptor<'a>> {
        validate_userspace_label(name, MAX_APP_NAME_LEN)?;
        for descriptor in self.entries.iter().take(self.len).flatten() {
            if descriptor.name == name {
                return Ok(*descriptor);
            }
        }
        Err(UserspaceError::AppNotFound)
    }

    /// Validates and accepts a host-mode launch plan.
    pub fn launch_declared(
        &self,
        caller: UserspaceRights,
        plan: AppLaunchPlan<'a>,
        audit_ready: bool,
    ) -> UserspaceResult<AppInstance<'a>> {
        plan.validate()?;
        let descriptor = self.find(plan.descriptor.name)?;
        caller.validate()?;
        caller.require(descriptor.required_rights)?;
        if descriptor.requires_audit
            && (!audit_ready || !caller.contains(UserspaceRights::AUDIT_VERIFY))
        {
            return Err(UserspaceError::AuditRequired);
        }
        let instance = AppInstance::new(descriptor.name, AppState::Launched, None, "", plan.trace);
        instance.validate()?;
        Ok(instance)
    }
}

impl<'a, const N: usize> Default for AppRegistry<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the built-in MVK demo application descriptor.
pub const fn demo_app_descriptor<'a>(trace: TraceContext) -> AppDescriptor<'a> {
    AppDescriptor::new(
        "mvk.demo.app",
        AppKind::Demo,
        "apps/mvk-demo",
        UserspaceRights(
            crate::USERSPACE_RIGHT_LAUNCH_APP
                | crate::USERSPACE_RIGHT_RUN_EXAMPLE
                | crate::USERSPACE_RIGHT_TRACE,
        ),
    )
    .with_trace(trace)
}
