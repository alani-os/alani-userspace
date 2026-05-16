use alani_userspace::*;

#[test]
fn repository_catalog_is_stable() {
    let catalog = userspace_catalog();
    assert_eq!(repository_name(), "alani-userspace");
    assert_eq!(module_names(), ["examples", "agents", "apps", "fixtures"]);
    assert_eq!(catalog.examples_schema, EXAMPLES_SCHEMA_VERSION);
    assert!(catalog.validate().is_ok());
    assert_eq!(component_info().status, ComponentStatus::Experimental);
}

#[test]
fn mvk_plan_covers_required_demonstration_syscalls() {
    let trace = TraceContext::root(1, 10);
    let plan = mvk_demonstration_plan(trace).unwrap();

    assert_eq!(plan.descriptor.kind, ExampleKind::Integration);
    assert_eq!(plan.len(), 5);
    assert_eq!(
        plan.step(0).unwrap().syscall,
        Some(UserspaceSyscall::SysInfo)
    );
    assert_eq!(
        plan.step(1).unwrap().syscall,
        Some(UserspaceSyscall::SysYield)
    );
    assert_eq!(
        plan.step(3).unwrap().syscall,
        Some(UserspaceSyscall::SysInfer)
    );
    assert_eq!(
        plan.step(4).unwrap().syscall,
        Some(UserspaceSyscall::SysAuditVerify)
    );

    let insufficient = UserspaceRights::RUN_EXAMPLE;
    assert_eq!(
        plan.authorize(insufficient, true).unwrap_err(),
        UserspaceError::AccessDenied
    );

    let full = UserspaceRights::RUN_EXAMPLE
        .union(UserspaceRights::RUN_AGENT)
        .union(UserspaceRights::COGNITION)
        .union(UserspaceRights::AUDIT_VERIFY)
        .union(UserspaceRights::TRACE);
    assert_eq!(
        plan.authorize(full, false).unwrap_err(),
        UserspaceError::AuditRequired
    );
    assert!(plan.authorize(full, true).is_ok());
}

#[test]
fn agent_registry_runs_hello_agent_and_denies_missing_rights() {
    let trace = TraceContext::root(2, 20);
    let hello = hello_agent_manifest(trace);
    let mut registry: AgentRegistry<2> = AgentRegistry::new();
    registry.register(hello).unwrap();
    assert_eq!(
        registry.register(hello).unwrap_err(),
        UserspaceError::Duplicate
    );

    let request = AgentRunRequest::new(hello, "", 10, trace);
    let denied = registry.run_declared(UserspaceRights::READ, request, false);
    assert_eq!(denied.unwrap_err(), UserspaceError::AccessDenied);

    let rights = UserspaceRights::RUN_AGENT
        .union(UserspaceRights::RUN_EXAMPLE)
        .union(UserspaceRights::TRACE);
    let record = registry.run_declared(rights, request, false).unwrap();
    assert_eq!(record.agent, "hello.agent");
    assert_eq!(record.state, AgentState::Completed);
    assert_eq!(record.output, "hello from alani userspace");
}

#[test]
fn apps_validate_launch_plans_and_audit_requirements() {
    let trace = TraceContext::root(3, 30);
    let app = demo_app_descriptor(trace);
    let mut registry: AppRegistry<2> = AppRegistry::new();
    registry.register(app).unwrap();

    let args = [AppArgument::positional("--dry-run")];
    let env = [AppArgument::named("mode", "host")];
    let plan = AppLaunchPlan::new(app, &args, &env, trace);
    let rights = UserspaceRights::LAUNCH_APP
        .union(UserspaceRights::RUN_EXAMPLE)
        .union(UserspaceRights::TRACE);
    let instance = registry.launch_declared(rights, plan, false).unwrap();
    assert_eq!(instance.app, "mvk.demo.app");
    assert_eq!(instance.state, AppState::Launched);

    let audited = AppDescriptor::new(
        "audit.app",
        AppKind::TestHarness,
        "apps/audit",
        UserspaceRights::LAUNCH_APP,
    )
    .with_audit();
    assert_eq!(
        audited.validate().unwrap_err(),
        UserspaceError::AuditRequired
    );
}

#[test]
fn fixtures_are_bounded_classified_and_authorized() {
    let trace = TraceContext::root(4, 40);
    let cognition = cognition_fixture(trace);
    let audit = audit_fixture(trace);
    let mut catalog: FixtureCatalog<4> = FixtureCatalog::new();
    catalog.register(cognition).unwrap();
    catalog.register(audit).unwrap();

    assert_eq!(
        catalog
            .read("fixtures/cognition.request", UserspaceRights::FIXTURE_READ)
            .unwrap_err(),
        UserspaceError::AccessDenied
    );

    let rights = UserspaceRights::FIXTURE_READ.union(UserspaceRights::COGNITION);
    let record = catalog.read("fixtures/cognition.request", rights).unwrap();
    assert_eq!(record.descriptor.kind, FixtureKind::CognitionRequest);
    assert!(!record.payload.is_empty());

    let sensitive = FixtureDescriptor::new("fixtures/sensitive", FixtureKind::Prompt, 4)
        .with_data(DataClass::Sensitive, RedactionState::UnredactedSensitive);
    assert_eq!(
        sensitive.validate().unwrap_err(),
        UserspaceError::SensitiveData
    );
}

#[test]
fn reserved_bits_and_invalid_traces_are_rejected() {
    assert_eq!(
        UserspaceRights::from_bits(1 << 63).unwrap_err(),
        UserspaceError::ReservedBits
    );
    assert_eq!(
        UserspaceSyscall::from_raw(0x0400),
        Some(UserspaceSyscall::SysInfer)
    );
    assert_eq!(UserspaceSyscall::from_raw(0xffff), None);

    let invalid_trace = TraceContext {
        trace_id: 0,
        span_id: 99,
        parent_span_id: 0,
        flags: 0,
    };
    assert_eq!(
        invalid_trace.validate().unwrap_err(),
        UserspaceError::InvalidTrace
    );
}
