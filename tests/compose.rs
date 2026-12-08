//! Compose generation (SPEC 4.2) and the container doctrine of 4.1 bis.
//!
//! Golden files under `tests/fixtures/compose/`: generation happens at every
//! launch, so the bytes must not move unless a decision moves. Refresh them
//! with `HQ_BLESS=1 cargo test --test compose` and read the diff.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nunki::compose::{
    AGENT_SERVICE, ComposeError, FIREWALL_SERVICE, NamedVolume, PROBER_SERVICE, PROOF_SERVICE,
    Plan, UserIds, generate, project_name,
};
use nunki::harness::Role;
use nunki::mission::Service;
use nunki::perimeter::{Sources, compute};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn services() -> Vec<Service> {
    vec![Service {
        name: "db".to_string(),
        reach: strings(&["db", "10.4.0.7"]),
        shared: false,
    }]
}

const SESSION: &str = "11111111-2222-4333-8444-555555555555";

fn plan(role: Role) -> Plan {
    let mission_services = match role {
        Role::Coder => Vec::new(),
        Role::Integrator | Role::Security => services(),
    };
    let perimeter = compute(
        role,
        &Sources {
            stack: &strings(&["index.crates.io", "static.crates.io"]),
            harness: &strings(&["api.anthropic.com", "statsig.anthropic.com"]),
            services: &mission_services,
            forge: &strings(&["github.com"]),
        },
    )
    .unwrap();

    let credentials = match role {
        Role::Coder => Vec::new(),
        _ => vec![(
            PathBuf::from("/Users/h/.nunki/demo/credentials/db.env"),
            PathBuf::from("/run/nunki/credentials/db.env"),
        )],
    };

    let mut volumes = vec![NamedVolume {
        name: "nunki-demo-1-harness".to_string(),
        at: PathBuf::from("/home/agent/.harness"),
    }];
    if role == Role::Security {
        // What a read-only tree still needs to write, from `writable.txt`.
        volumes.push(NamedVolume {
            name: "nunki-demo-1-target".to_string(),
            at: PathBuf::from("/work/tree/target"),
        });
    }

    let mut environment = BTreeMap::new();
    environment.insert("HQ_ROLE".to_string(), format!("{role:?}").to_lowercase());

    Plan {
        session: "11111111-2222-4333-8444-555555555555".into(),
        slot: "demo-1".to_string(),
        role,
        image: "nunki/rust:1".to_string(),
        firewall_image: "nunki/firewall:1".to_string(),
        user: UserIds { uid: 501, gid: 20 },
        tree: PathBuf::from("/Users/h/code/demo-slot-1"),
        tree_at: PathBuf::from("/work/tree"),
        mission_dir: PathBuf::from("/Users/h/.nunki/demo/hq/missions/m1"),
        mission_dir_at: PathBuf::from("/work/mission"),
        stack_scripts: vec![(
            PathBuf::from("/Users/h/.nunki/demo/stacks/rust/prepush.sh"),
            PathBuf::from("/work/stack/prepush.sh"),
        )],
        credentials,
        // The golden files freeze a profile without one: `nunki check` is
        // what proves a real database reaches the container.
        advisories: vec![],
        secrets: None,
        kept_out: nunki::forge::kept_out(std::path::Path::new("/Users/h/.nunki/demo")),
        volumes,
        environment,
        command: strings(&["sleep", "infinity"]),
        perimeter,
        project_services: None,
        prober: None,
        proof: Some(nunki::compose::ProofPlan {
            copy: NamedVolume {
                name: "nunki-demo-1-proof.m1.0123abcd4567".to_string(),
                at: PathBuf::from("/work/proof"),
            },
            mirror: (
                PathBuf::from("/Users/h/code/.nunki-git/demo-slot-1"),
                PathBuf::from("/nunki/mirror"),
            ),
            caches: vec![NamedVolume {
                name: "nunki-demo-1-proof.m1.0123abcd4567.-home-agent--cargo-registry".to_string(),
                at: PathBuf::from("/home/agent/.cargo/registry"),
            }],
        }),
        start: None,
    }
}

fn golden(name: &str, produced: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/compose")
        .join(name);
    if std::env::var_os("HQ_BLESS").is_some() {
        std::fs::write(&path, produced).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e} — bless with HQ_BLESS=1", path.display()));
    assert_eq!(produced, expected, "{} moved", path.display());
}

#[test]
fn the_mission_profile_is_stable() {
    golden(
        "mission.yml",
        &generate(&plan(Role::Coder), &dialect()).unwrap(),
    );
}

#[test]
fn the_system_profile_of_the_integrator_is_stable() {
    golden(
        "system-integrator.yml",
        &generate(&plan(Role::Integrator), &dialect()).unwrap(),
    );
}

#[test]
fn the_system_profile_of_the_security_agent_is_stable() {
    golden(
        "system-security.yml",
        &generate(&plan(Role::Security), &dialect()).unwrap(),
    );
}

#[test]
fn generating_twice_yields_the_same_bytes() {
    let plan = plan(Role::Integrator);
    assert_eq!(
        generate(&plan, &dialect()).unwrap(),
        generate(&plan, &dialect()).unwrap()
    );
}

#[test]
fn the_agent_joins_the_firewall_and_waits_for_it() {
    // Measured against Docker Compose v5.1.2: in the other direction the
    // agent starts first and has a network before any rule is laid.
    let yaml = generate(&plan(Role::Coder), &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    let agent = &doc["services"][AGENT_SERVICE];
    let firewall = &doc["services"][FIREWALL_SERVICE];

    assert_eq!(
        agent["network_mode"].as_str(),
        Some("service:firewall"),
        "the agent must join the firewall's namespace"
    );
    assert!(
        firewall["network_mode"].is_null(),
        "the firewall owns the namespace, it joins nothing"
    );
    assert_eq!(
        agent["depends_on"]["firewall"]["condition"].as_str(),
        Some("service_healthy"),
        "a sidecar that fails is an agent that does not start"
    );
    assert!(
        !firewall["healthcheck"].is_null(),
        "without a healthcheck, service_healthy can never be met"
    );
}

#[test]
fn the_agent_has_no_power_and_the_firewall_has_it_all() {
    let yaml = generate(&plan(Role::Coder), &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    let agent = &doc["services"][AGENT_SERVICE];
    let firewall = &doc["services"][FIREWALL_SERVICE];

    assert_eq!(agent["cap_drop"][0].as_str(), Some("ALL"));
    assert!(agent["cap_add"].is_null(), "the agent gains no capability");
    assert_eq!(
        agent["security_opt"][0].as_str(),
        Some("no-new-privileges:true")
    );
    assert_eq!(agent["user"].as_str(), Some("501:20"));

    assert_eq!(firewall["cap_drop"][0].as_str(), Some("ALL"));
    let caps: Vec<_> = firewall["cap_add"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(caps, vec!["NET_ADMIN", "NET_RAW", "SETUID", "SETGID"]);
}

#[test]
fn the_agent_declares_no_network_because_compose_refuses_both() {
    // "mutually exclusive `network_mode` and `networks`: invalid compose
    // project" — measured. The firewall is what attaches to the services.
    let yaml = generate(&plan(Role::Integrator), &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    assert!(doc["services"][AGENT_SERVICE]["networks"].is_null());
    assert!(doc["services"][AGENT_SERVICE]["ports"].is_null());
}

/// A plan as a launch makes it, with everything an agent's container may
/// carry and the proof container must not: the harness's start directory,
/// its state, a role's cache, an environment, an advisory database and the
/// human's rulings on secrets.
fn loaded_plan(role: Role) -> Plan {
    let mut plan = plan(role);
    plan.start = Some((
        PathBuf::from("/Users/h/.nunki/demo/hq/start/demo-1"),
        PathBuf::from("/nunki/start"),
    ));
    plan.volumes.push(NamedVolume {
        name: "nunki-demo-1-cache.m1.coder.-home-agent--cargo-registry".to_string(),
        at: PathBuf::from("/home/agent/.cargo/registry"),
    });
    plan.advisories = vec![(
        PathBuf::from("/Users/h/advisory-db"),
        PathBuf::from("/nunki/advisories"),
    )];
    plan.secrets = Some((
        PathBuf::from("/Users/h/.nunki/demo/hq/secrets.json"),
        PathBuf::from("/nunki/secrets.json"),
    ));
    plan
}

/// The generated file of `plan`, read back.
fn document(plan: &Plan) -> nunki::yaml::Value {
    nunki::yaml::from_str(&generate(plan, &dialect()).unwrap()).unwrap()
}

/// The mounts of `service` in `doc`, as the file spells them.
fn mounts_in(doc: &nunki::yaml::Value, service: &str) -> Vec<String> {
    doc["services"][service]["volumes"]
        .as_sequence()
        .unwrap_or_else(|| panic!("{service} mounts nothing"))
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

const COPY: &str = "nunki-demo-1-proof.m1.0123abcd4567:/work/proof";
const PROOF_CACHE: &str =
    "nunki-demo-1-proof.m1.0123abcd4567.-home-agent--cargo-registry:/home/agent/.cargo/registry";

/// The clean copy of `HEAD` is mounted by the proof container and by no
/// agent's, whatever the role (SPEC 4.2): an agent that could write into it
/// would have the next gate replay a proof on what it left there.
#[test]
fn the_proof_container_alone_mounts_the_copy_whatever_the_role() {
    for role in Role::ALL {
        let doc = document(&loaded_plan(role));
        assert!(
            mounts_in(&doc, PROOF_SERVICE).contains(&COPY.to_string()),
            "{role:?}: {:?}",
            mounts_in(&doc, PROOF_SERVICE)
        );
        let agent = mounts_in(&doc, AGENT_SERVICE);
        assert!(
            !agent.iter().any(|m| m.starts_with("nunki-demo-1-proof")
                || m.split(':').nth(1) == Some("/work/proof")),
            "{role:?}: the agent mounts the copy: {agent:?}"
        );
        assert!(
            doc["volumes"]
                .as_mapping()
                .unwrap()
                .contains_key(&nunki::yaml::Value::from(
                    "nunki-demo-1-proof.m1.0123abcd4567"
                )),
            "{role:?}: the copy is mounted and not declared"
        );
    }
}

/// The proof container holds no power the agent's does not: the stack's
/// image, the human's uid, every capability dropped, no new privilege, an
/// init — and the firewall's namespace, so its perimeter is the profile's.
#[test]
fn the_proof_container_holds_no_power_the_agent_does_not() {
    for role in Role::ALL {
        let doc = document(&loaded_plan(role));
        let proof = &doc["services"][PROOF_SERVICE];
        let agent = &doc["services"][AGENT_SERVICE];
        assert_eq!(proof["image"], agent["image"], "{role:?}");
        assert_eq!(proof["user"].as_str(), Some("501:20"), "{role:?}");
        assert_eq!(
            proof["cap_drop"]
                .as_sequence()
                .map(|c| c.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>()),
            Some(vec!["ALL"]),
            "{role:?}"
        );
        assert!(
            proof["cap_add"].is_null(),
            "{role:?}: it gains a capability"
        );
        assert_eq!(
            proof["security_opt"]
                .as_sequence()
                .map(|c| c.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>()),
            Some(vec!["no-new-privileges:true"]),
            "{role:?}"
        );
        assert_eq!(proof["init"].as_bool(), Some(true), "{role:?}");
        assert_eq!(
            proof["network_mode"].as_str(),
            Some("service:firewall"),
            "{role:?}: it must join the firewall's namespace"
        );
        assert_eq!(
            proof["depends_on"]["firewall"]["condition"].as_str(),
            Some("service_healthy"),
            "{role:?}: it must not start before the rules are laid"
        );
        assert!(proof["networks"].is_null(), "{role:?}");
        assert!(proof["ports"].is_null(), "{role:?}");
        assert_eq!(proof["working_dir"].as_str(), Some("/work/proof"));
    }
}

/// No harness runs in the proof container and nothing of one reaches it:
/// no start directory, no harness state, no role's cache, no environment —
/// and no test credential, even in a system profile, whose agent has them.
#[test]
fn the_proof_container_holds_no_harness_and_no_secret() {
    for role in Role::ALL {
        let plan = loaded_plan(role);
        let doc = document(&plan);
        let proof = &doc["services"][PROOF_SERVICE];
        let mounts = mounts_in(&doc, PROOF_SERVICE);
        let agent = mounts_in(&doc, AGENT_SERVICE);
        // What the agent carries, so that its absence here means something.
        for carried in [
            "/nunki/start",
            "/home/agent/.harness",
            "nunki-demo-1-cache.m1.coder.-home-agent--cargo-registry",
        ] {
            assert!(
                agent.iter().any(|m| m.contains(carried)),
                "{role:?}: the agent carries no {carried}: {agent:?}"
            );
            assert!(
                !mounts.iter().any(|m| m.contains(carried)),
                "{role:?}: the proof container carries {carried}: {mounts:?}"
            );
        }
        // And no named volume of the agent's at all: a role's cache is the
        // role's agent's to write, even where the proof keeps its own.
        for named in agent.iter().filter(|m| !m.starts_with('/')) {
            assert!(
                !mounts.contains(named),
                "{role:?}: the proof container shares {named} with the agent"
            );
        }
        for (host, at) in &plan.credentials {
            assert!(
                agent
                    .iter()
                    .any(|m| m.starts_with(&*host.to_string_lossy())),
                "{role:?}: {agent:?}"
            );
            assert!(
                !mounts
                    .iter()
                    .any(|m| m.contains(&*host.to_string_lossy())
                        || m.contains(&*at.to_string_lossy())),
                "{role:?}: a credential reaches the proof container: {mounts:?}"
            );
        }
        assert!(
            matches!(role, Role::Coder) || !plan.credentials.is_empty(),
            "the system profiles carry credentials, so their absence is measured"
        );
        assert!(
            proof["environment"].is_null(),
            "{role:?}: {:?}",
            proof["environment"]
        );
    }
}

/// Everything the proof container binds is read-only — the slot's mirror and
/// the mission folder
/// as a whole, so code the proof runs cannot write `VERDICT.json` — and it
/// binds no tree. What it writes is its own named volumes: the copy and its
/// caches.
#[test]
fn everything_the_proof_container_binds_is_read_only() {
    for role in Role::ALL {
        let doc = document(&loaded_plan(role));
        let mounts = mounts_in(&doc, PROOF_SERVICE);
        for wanted in [
            "/Users/h/code/.nunki-git/demo-slot-1:/nunki/mirror:ro",
            "/Users/h/.nunki/demo/hq/missions/m1:/work/mission:ro",
            "/Users/h/.nunki/demo/stacks/rust/prepush.sh:/work/stack/prepush.sh:ro",
            "/Users/h/advisory-db:/nunki/advisories:ro",
            "/Users/h/.nunki/demo/hq/secrets.json:/nunki/secrets.json:ro",
        ] {
            assert!(
                mounts.contains(&wanted.to_string()),
                "{role:?}: {wanted} in {mounts:?}"
            );
        }
        for mount in &mounts {
            assert!(
                mount == COPY
                    || mount == PROOF_CACHE
                    || (mount.starts_with('/') && mount.ends_with(":ro")),
                "{role:?}: {mount} is writable"
            );
        }
        // Not the slot's tree, which the agent writes: the copy comes from
        // the mirror alone.
        assert!(
            !mounts
                .iter()
                .any(|m| m.split(':').nth(1) == Some("/work/tree")),
            "{role:?}: the proof container mounts the tree: {mounts:?}"
        );
        for file in nunki::compose::any_agent_writable() {
            assert!(
                mounts_of(&mounts, file).is_empty(),
                "{role:?}: {file} is mounted on its own: {mounts:?}"
            );
        }
    }
}

/// A plan that hands the agent the copy is refused, by the volume's name or
/// by its path: either way the agent would write what the proof reads.
#[test]
fn a_plan_handing_the_copy_to_the_agent_is_refused() {
    for role in Role::ALL {
        let mut by_name = plan(role);
        by_name.volumes.push(NamedVolume {
            name: "nunki-demo-1-proof.m1.0123abcd4567".to_string(),
            at: PathBuf::from("/elsewhere"),
        });
        assert!(
            matches!(
                generate(&by_name, &dialect()),
                Err(ComposeError::CopyInAgent(name)) if name == "nunki-demo-1-proof.m1.0123abcd4567"
            ),
            "{role:?}"
        );
        let mut by_path = plan(role);
        by_path.volumes.push(NamedVolume {
            name: "nunki-demo-1-other".to_string(),
            at: PathBuf::from("/work/proof"),
        });
        assert!(
            matches!(
                generate(&by_path, &dialect()),
                Err(ComposeError::CopyInAgent(name)) if name == "nunki-demo-1-other"
            ),
            "{role:?}"
        );
        let mut beside = plan(role);
        beside.volumes.push(NamedVolume {
            name: "nunki-demo-1-other".to_string(),
            at: PathBuf::from("/elsewhere"),
        });
        assert!(generate(&beside, &dialect()).is_ok(), "{role:?}");
        // A cache of the proof's, by its name, wherever the agent would
        // mount it.
        let mut cache = plan(role);
        cache.volumes.push(NamedVolume {
            name: "nunki-demo-1-proof.m1.0123abcd4567.-home-agent--cargo-registry".to_string(),
            at: PathBuf::from("/elsewhere"),
        });
        assert!(
            matches!(
                generate(&cache, &dialect()),
                Err(ComposeError::CopyInAgent(name)) if name.ends_with("cargo-registry")
            ),
            "{role:?}"
        );
        // A role's own cache where the proof keeps its own is the role's:
        // the proof's is told apart by its name, not by where it lands.
        let mut own = plan(role);
        own.volumes.push(NamedVolume {
            name: "nunki-demo-1-cache.m1.coder.-home-agent--cargo-registry".to_string(),
            at: PathBuf::from("/home/agent/.cargo/registry"),
        });
        assert!(generate(&own, &dialect()).is_ok(), "{role:?}");
    }
}

/// A plan with no copy has no proof container, and declares no copy.
#[test]
fn a_plan_without_a_copy_has_no_proof_container() {
    let mut plan = plan(Role::Coder);
    plan.proof = None;
    let doc = document(&plan);
    assert!(doc["services"][PROOF_SERVICE].is_null());
    assert!(
        !doc["volumes"]
            .as_mapping()
            .unwrap()
            .contains_key(&nunki::yaml::Value::from(
                "nunki-demo-1-proof.m1.0123abcd4567"
            ))
    );
}

#[test]
fn the_allowlist_reaches_the_sidecar_and_only_the_sidecar() {
    let coder = generate(&plan(Role::Coder), &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&coder).unwrap();
    let env = &doc["services"][FIREWALL_SERVICE]["environment"];
    assert_eq!(
        env["HQ_ALLOW_DOMAINS"].as_str(),
        Some("api.anthropic.com,index.crates.io,static.crates.io,statsig.anthropic.com")
    );
    assert_eq!(env["HQ_ALLOW_ADDRESSES"].as_str(), Some(""));
    assert!(
        doc["services"][AGENT_SERVICE]["environment"]["HQ_ALLOW_DOMAINS"].is_null(),
        "the agent is not told its own allowlist by the generator"
    );

    let integrator = generate(&plan(Role::Integrator), &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&integrator).unwrap();
    let env = &doc["services"][FIREWALL_SERVICE]["environment"];
    assert!(env["HQ_ALLOW_DOMAINS"].as_str().unwrap().contains(",db,"));
    assert_eq!(env["HQ_ALLOW_ADDRESSES"].as_str(), Some("10.4.0.7"));
}

#[test]
fn the_security_agent_reads_the_tree_and_the_others_write_it() {
    for (role, mode) in [
        (Role::Coder, "rw"),
        (Role::Integrator, "rw"),
        (Role::Security, "ro"),
    ] {
        let yaml = generate(&plan(role), &dialect()).unwrap();
        let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
        let mounts: Vec<_> = doc["services"][AGENT_SERVICE]["volumes"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        let tree = mounts
            .iter()
            .find(|m| m.contains("demo-slot-1:/work/tree:"))
            .unwrap_or_else(|| panic!("{role:?} has no tree mount in {mounts:?}"));
        assert!(tree.ends_with(&format!(":{mode}")), "{role:?}: {tree}");
    }
}

/// The scripts that judge the agent reach it from the project's home, one
/// file at a time and read-only — never the stack's directory, whose
/// Dockerfile and allowlist are read on the host only.
#[test]
fn the_stacks_scripts_are_mounted_read_only_one_file_at_a_time() {
    for role in [Role::Coder, Role::Integrator, Role::Security] {
        let yaml = generate(&plan(role), &dialect()).unwrap();
        let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
        let mounts: Vec<_> = doc["services"][AGENT_SERVICE]["volumes"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        assert!(
            mounts.contains(
                &"/Users/h/.nunki/demo/stacks/rust/prepush.sh:/work/stack/prepush.sh:ro"
                    .to_string()
            ),
            "{role:?}: {mounts:?}"
        );
        assert!(
            !mounts
                .iter()
                .any(|m| m.contains("/stacks/rust:") || m.contains("/stacks/rust/:")),
            "{role:?} mounts the whole stack directory: {mounts:?}"
        );
    }
}

/// The agent's volumes, as the generated file holds them.
fn agent_mounts(plan: &Plan) -> Vec<String> {
    let yaml = generate(plan, &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    doc["services"][AGENT_SERVICE]["volumes"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

/// The mission folder's mounts that name `file`, whatever their mode.
fn mounts_of(mounts: &[String], file: &str) -> Vec<String> {
    let suffix = format!("/{file}");
    mounts
        .iter()
        .filter(|m| m.split(':').any(|part| part.ends_with(&suffix)))
        .cloned()
        .collect()
}

#[test]
fn the_mission_folder_is_read_only_but_for_the_files_the_role_writes() {
    for role in Role::ALL {
        let mounts = agent_mounts(&plan(role));

        assert!(
            mounts.contains(&"/Users/h/.nunki/demo/hq/missions/m1:/work/mission:ro".to_string()),
            "{role:?}: {mounts:?}"
        );
        for file in nunki::compose::agent_writable(role) {
            let expected =
                format!("/Users/h/.nunki/demo/hq/missions/m1/{file}:/work/mission/{file}:rw");
            assert!(
                mounts.contains(&expected),
                "{role:?}: missing {expected} in {mounts:?}"
            );
        }
        // Nothing of the folder is mounted read-write but what the role's
        // list names: the folder itself, then one line per file.
        let folder: Vec<_> = mounts
            .iter()
            .filter(|m| m.contains("/work/mission"))
            .collect();
        assert_eq!(
            folder.len(),
            1 + nunki::compose::agent_writable(role).len(),
            "{role:?}: {folder:?}"
        );
        // MISSION.md is inside the read-only mount and nowhere else: the
        // header the run is framed by cannot be rewritten by the run
        // (SPEC 4.1).
        assert!(
            !mounts.iter().any(|m| m.contains("MISSION.md")),
            "{role:?}: {mounts:?}"
        );
    }
}

/// SPEC 4.5, "Un constat accepté n'est pas un constat corrigé": the security
/// agent's words reach the pull request only through the section `nunki`
/// writes from its verdict. `PR.md` stays readable to it through the
/// folder's read-only mount, and is mounted over it for the two others.
#[test]
fn pr_md_is_writable_for_the_coder_and_the_integrator_and_not_for_the_security_agent() {
    let pr = "/Users/h/.nunki/demo/hq/missions/m1/PR.md:/work/mission/PR.md:rw".to_string();

    for role in [Role::Coder, Role::Integrator] {
        let mounts = agent_mounts(&plan(role));
        assert_eq!(mounts_of(&mounts, "PR.md"), vec![pr.clone()], "{role:?}");
    }

    // The profile the security agent runs in, the system one, with and
    // without the mission's services and credentials: whichever it is,
    // nothing mounts PR.md, and the folder is read-only.
    let mut bare = plan(Role::Security);
    bare.credentials.clear();
    bare.volumes.truncate(1);
    for plan in [plan(Role::Security), bare] {
        assert_eq!(
            nunki::perimeter::Profile::of(plan.role),
            nunki::perimeter::Profile::System
        );
        let mounts = agent_mounts(&plan);
        assert_eq!(mounts_of(&mounts, "PR.md"), Vec::<String>::new());
        assert!(
            mounts.contains(&"/Users/h/.nunki/demo/hq/missions/m1:/work/mission:ro".to_string()),
            "{mounts:?}"
        );
        // What it does write is still there: its report is its deliverable.
        assert!(
            mounts.contains(
                &"/Users/h/.nunki/demo/hq/missions/m1/VERDICT.json:/work/mission/VERDICT.json:rw"
                    .to_string()
            ),
            "{mounts:?}"
        );
    }

    // The coder's is the mission profile; the integrator's the system one.
    assert_eq!(
        nunki::perimeter::Profile::of(Role::Coder),
        nunki::perimeter::Profile::Mission
    );
    assert_eq!(
        nunki::perimeter::Profile::of(Role::Integrator),
        nunki::perimeter::Profile::System
    );
}

/// Survivors only ever go back to the coder (SPEC 4.4), and what decides who
/// wrote a line of `MUTANTS.triage.json` is the mount: read-write in the
/// coder's profile, the mission one, and in no profile the integrator or
/// the security agent runs in, the system one — with or without the
/// mission's services and credentials. There it stays readable through the
/// folder's own read-only mount, and nothing else of the role's list moves.
#[test]
fn the_triage_file_is_read_write_for_the_coder_and_for_no_other_role() {
    let folder = "/Users/h/.nunki/demo/hq/missions/m1:/work/mission:ro".to_string();
    let triage = format!(
        "/Users/h/.nunki/demo/hq/missions/m1/{0}:/work/mission/{0}:rw",
        nunki::mutants::TRIAGE_FILE
    );

    for role in Role::ALL {
        let mut bare = plan(role);
        bare.credentials.clear();
        bare.volumes.truncate(1);
        for plan in [plan(role), bare] {
            let mounts = agent_mounts(&plan);
            let (profile, expected) = match role {
                Role::Coder => (nunki::perimeter::Profile::Mission, vec![triage.clone()]),
                Role::Integrator | Role::Security => {
                    (nunki::perimeter::Profile::System, Vec::new())
                }
            };
            assert_eq!(nunki::perimeter::Profile::of(role), profile, "{role:?}");
            assert_eq!(
                mounts_of(&mounts, nunki::mutants::TRIAGE_FILE),
                expected,
                "{role:?}: {mounts:?}"
            );
            assert!(mounts.contains(&folder), "{role:?}: {mounts:?}");
        }
    }

    // Every other file is where it was: the triage file is the one change.
    assert_eq!(
        nunki::compose::agent_writable(Role::Coder),
        ["JOURNAL.md", "PR.md", "VERDICT.json", "MUTANTS.triage.json"]
    );
    assert_eq!(
        nunki::compose::agent_writable(Role::Integrator),
        ["JOURNAL.md", "PR.md", "VERDICT.json"]
    );
    assert_eq!(
        nunki::compose::agent_writable(Role::Security),
        ["JOURNAL.md", "VERDICT.json"]
    );
}

/// The folder's files exist before any profile is lifted, `PR.md` included:
/// the security agent reads it even though it is not mounted for it. So is
/// `MUTANTS.triage.json`, which only the coder writes: `ensure_writable`
/// creates it from this list before the integrator's or the security agent's
/// lift as well, and a source missing at the coder's next lift would come
/// back from the engine as a directory.
#[test]
fn every_file_some_role_writes_is_a_bind_source_and_only_those() {
    assert_eq!(
        nunki::compose::any_agent_writable(),
        vec!["JOURNAL.md", "PR.md", "VERDICT.json", "MUTANTS.triage.json"]
    );
}

#[test]
fn credentials_are_read_only_and_never_on_the_mission_profile() {
    let yaml = generate(&plan(Role::Integrator), &dialect()).unwrap();
    assert!(yaml.contains("/run/nunki/credentials/db.env:ro"), "{yaml}");

    let mut coder = plan(Role::Coder);
    coder.credentials = vec![(
        PathBuf::from("/Users/h/.nunki/demo/credentials/db.env"),
        PathBuf::from("/run/nunki/credentials/db.env"),
    )];
    assert!(matches!(
        generate(&coder, &dialect()).unwrap_err(),
        ComposeError::CredentialsOnMissionProfile(1)
    ));
}

fn services_file(text: &str) -> nunki::compose::services::ServicesFile {
    nunki::compose::services::ServicesFile::parse(text).expect("the services file parses")
}

/// What lands in the generated file is nunki's rendering of the project's
/// services, read back — not the file's bytes.
#[test]
fn the_projects_services_are_lifted_as_nunkis_rendering() {
    let mut plan = plan(Role::Integrator);
    let project = services_file(
        "services:\n  db:\n    image: postgres:16\n    environment:\n      PGHOST: ${HOME}\n    \
         healthcheck:\n      test: [\"CMD\", \"pg_isready\"]\n",
    );
    let rendered: nunki::yaml::Value = nunki::yaml::from_str(&project.render()).unwrap();
    let digest = project.digest();
    plan.project_services = Some(nunki::compose::services::Lifted::whole(project));
    let yaml = generate(&plan, &dialect()).unwrap();
    let mut doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    // nunki's own label says which rendering the container came from …
    assert_eq!(
        doc["services"]["db"]["labels"][nunki::compose::services::LABEL].as_str(),
        Some(digest.as_str()),
        "{yaml}"
    );
    // … and, but for nunki's own keys, the service is the rendering read
    // back.
    let db = doc
        .get_mut("services")
        .and_then(|s| s.get_mut("db"))
        .and_then(nunki::yaml::Value::as_mapping_mut)
        .unwrap();
    for key in FENCE_KEYS {
        db.remove(key);
    }
    assert_eq!(doc["services"]["db"], rendered["services"]["db"], "{yaml}");
    assert_eq!(doc["services"]["db"]["image"].as_str(), Some("postgres:16"));
    assert_eq!(
        doc["services"]["db"]["environment"]["PGHOST"].as_str(),
        Some("$${HOME}"),
        "Compose interpolates nothing: {yaml}"
    );
    assert_eq!(
        doc["services"]["db"]["healthcheck"]["test"][1].as_str(),
        Some("pg_isready")
    );
}

/// The closed model refuses these names; the generator refuses them again
/// on the document, so a service nunki writes is never overwritten by one a
/// model built some other way carries.
#[test]
fn a_project_service_may_not_take_a_name_hq_reserves() {
    for reserved in [
        FIREWALL_SERVICE,
        AGENT_SERVICE,
        PROOF_SERVICE,
        PROBER_SERVICE,
    ] {
        let mut plan = plan(Role::Integrator);
        plan.prober = Some(Default::default());
        let mut project = nunki::compose::services::ServicesFile::default();
        project.services.insert(
            reserved.to_string(),
            nunki::compose::services::ProjectService {
                image: "nginx".to_string(),
                ..Default::default()
            },
        );
        plan.project_services = Some(nunki::compose::services::Lifted::whole(project));
        assert!(
            matches!(generate(&plan, &dialect()).unwrap_err(), ComposeError::ReservedService(name) if name == reserved),
            "{reserved} should be refused"
        );
    }
}

/// nunki's prober has a field of its own and lands beside the firewall and
/// the agent, with what it holds and the project's model would refuse.
#[test]
fn the_prober_travels_apart_from_the_projects_services() {
    let mut plan = plan(Role::Coder);
    plan.prober = Some(nunki::compose::model::Service {
        image: "img/probe".to_string(),
        network_mode: Some("service:firewall".to_string()),
        ..Default::default()
    });
    let yaml = generate(&plan, &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    assert_eq!(
        doc["services"][PROBER_SERVICE]["network_mode"].as_str(),
        Some("service:firewall"),
        "{yaml}"
    );
    assert!(
        generate(&self::plan(Role::Coder), &dialect())
            .map(|y| !y.contains(PROBER_SERVICE))
            .unwrap()
    );
}

#[test]
fn the_project_name_is_stable_across_profiles_and_legal_for_compose() {
    // Same slot, three profiles, one project name: this is what keeps the
    // project's services up between profiles (measured).
    let names: Vec<_> = [Role::Coder, Role::Integrator, Role::Security]
        .iter()
        .map(|role| {
            let yaml = generate(&plan(*role), &dialect()).unwrap();
            let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
            doc["name"].as_str().unwrap().to_string()
        })
        .collect();
    assert_eq!(names, vec!["nunki-11111111-demo-1"; 3]);

    // Compose refuses anything else: "must consist only of lowercase
    // alphanumeric characters, hyphens, and underscores as well as start
    // with a letter or number" — measured.
    assert_eq!(
        project_name(SESSION, "Feat/Mission Resume").unwrap(),
        "nunki-11111111-feat-mission-resume"
    );
    assert_eq!(project_name(SESSION, "_1").unwrap(), "nunki-11111111-1");
    assert!(matches!(
        project_name(SESSION, "///"),
        Err(ComposeError::SlotName(_))
    ));
}

/// Two projects, two slots of the same name, two Compose projects.
///
/// If two projects each have a slot called `one` and both become the Compose
/// project `nunki-one`, they share one set of containers, one network, and
/// one harness volume holding both projects' sessions. Starting a mission on
/// either recreates the other's containers under a running agent, and each
/// HQ's own `locks/one` says the slot is free.
#[test]
fn a_slot_of_the_same_name_in_another_session_is_another_compose_project() {
    let one = project_name("b885dda8-689d-4f98-a5f0-093d68f58f6d", "one").unwrap();
    let other = project_name("127b7deb-e2c6-42be-90eb-968793abaade", "one").unwrap();
    assert_ne!(one, other);
    assert_eq!(one, "nunki-b885dda8-one");
    assert_eq!(other, "nunki-127b7deb-one");

    // The session comes first, so `docker ps` groups a project's containers
    // together — the reading that was impossible before.
    assert!(one.starts_with("nunki-b885dda8-"), "{one}");

    // And the same session with two slots is still two projects.
    assert_ne!(
        project_name("b885dda8-689d-4f98-a5f0-093d68f58f6d", "two").unwrap(),
        one
    );
}

#[test]
fn a_relative_host_path_is_refused_before_the_engine_sees_it() {
    let mut plan = plan(Role::Coder);
    plan.tree = PathBuf::from("relative/tree");
    assert!(matches!(
        generate(&plan, &dialect()).unwrap_err(),
        ComposeError::RelativePath { .. }
    ));
}

#[test]
fn an_empty_allowlist_is_refused() {
    let mut plan = plan(Role::Coder);
    plan.perimeter = Default::default();
    assert!(matches!(
        generate(&plan, &dialect()).unwrap_err(),
        ComposeError::EmptyPerimeter
    ));
}

/// Everything above proves what `nunki` writes; this one proves the engine
/// accepts it. Skipped, not failed, on a machine without a container engine
/// (SPEC 4.2 bis, CI on two platforms).
#[test]
fn a_real_compose_accepts_every_generated_profile() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no `docker compose` on this machine");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    for role in [Role::Coder, Role::Integrator, Role::Security] {
        let mut plan = plan(role);
        if role != Role::Coder {
            plan.project_services = Some(nunki::compose::services::Lifted::whole(services_file(
                "services:\n  db:\n    image: postgres:16\n",
            )));
        }
        let file = dir.path().join(format!("{role:?}.yml"));
        std::fs::write(&file, generate(&plan, &dialect()).unwrap()).unwrap();

        let out = engine.config(&file);
        assert!(
            out.status.success(),
            "{role:?} rejected by the engine:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let normalised = String::from_utf8_lossy(&out.stdout);
        // `no` must survive as a string, not become the boolean it is in
        // YAML 1.1. Quoted either way: Compose 5.1.3 writes `"no"` and 5.5.0
        // writes `'no'`, the same string. A text match and not a parse, since
        // a YAML 1.2 parser reads a bare `no` as a string too.
        assert!(
            [r#"restart: "no""#, "restart: 'no'"]
                .iter()
                .any(|quoted| normalised.contains(quoted)),
            "{normalised}"
        );
    }
}

/// And the shape the generator refuses to write is one the engine refuses
/// too — the reason the agent carries no `networks:`.
#[test]
fn a_real_compose_refuses_an_agent_that_declares_both() {
    let Some(engine) = engine() else {
        eprintln!("skipped: no `docker compose` on this machine");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("both.yml");
    std::fs::write(
        &file,
        "services:\n  firewall:\n    image: alpine\n  agent:\n    image: alpine\n    network_mode: \"service:firewall\"\n    networks: [db]\nnetworks:\n  db:\n",
    )
    .unwrap();
    let out = engine.config(&file);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("mutually exclusive"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

struct Engine;

impl Engine {
    fn config(&self, file: &Path) -> std::process::Output {
        let (program, leading) = compose_command();
        std::process::Command::new(program)
            .args(leading)
            .args(["-f"])
            .arg(file)
            .arg("config")
            .output()
            .expect("the compose command is on the path")
    }
}

/// `docker compose` by default; `HQ_COMPOSE` overrides it, so the same
/// checks can be run against another version of the engine.
fn compose_command() -> (String, Vec<String>) {
    let raw = std::env::var("HQ_COMPOSE").unwrap_or_else(|_| "docker compose".to_string());
    let mut words = raw.split_whitespace().map(str::to_string);
    let program = words.next().expect("HQ_COMPOSE must name a program");
    (program, words.collect())
}

fn engine() -> Option<Engine> {
    let (program, leading) = compose_command();
    let ok = std::process::Command::new(program)
        .args(leading)
        .arg("version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    ok.then_some(Engine)
}

#[test]
fn a_project_declaring_no_network_gets_no_networks_block() {
    // Measured: services and firewall both land on the generated default
    // network and reach each other there, so nunki invents nothing.
    let yaml = generate(&plan(Role::Integrator), &dialect()).unwrap();
    assert!(!yaml.contains("\nnetworks:"), "{yaml}");
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    assert!(doc["services"][FIREWALL_SERVICE]["networks"].is_null());
}

/// The engine's dialect, which the generator needs and must not spell
/// itself. Docker's, since Docker is the first version's only target.
fn dialect() -> nunki::engine::Dialect {
    nunki::engine::Dialect {
        netns: nunki::engine::Netns::Service,
        host_alias: "host.docker.internal".to_string(),
        userns: None,
    }
}

/// A project's own volumes are declared beside nunki's. Measured on
/// Compose v5.1.2: without them, a service naming a volume the
/// document does not declare makes the whole project invalid — `service "db"
/// refers to undefined volume dbdata` — and they are exactly where a
/// project keeps the state a profile switch must not take with it.
#[test]
fn the_projects_volumes_are_declared_beside_hqs() {
    let mut plan = plan(Role::Integrator);
    plan.project_services = Some(nunki::compose::services::Lifted::whole(services_file(
        "services:\n  db:\n    image: postgres:16\n    volumes:\n      - dbdata:/data\n\
         volumes:\n  dbdata:\n",
    )));

    let yaml = generate(&plan, &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    let volumes = doc["volumes"].as_mapping().expect("volumes are declared");
    assert!(
        volumes.contains_key(&nunki::yaml::Value::from("dbdata")),
        "{yaml}"
    );
    assert_eq!(
        doc["services"]["db"]["volumes"][0].as_str(),
        Some("dbdata:/data")
    );
    // And nunki's own are still there: the two sets are merged, not replaced.
    assert!(
        volumes.contains_key(&nunki::yaml::Value::from("nunki-demo-1-harness")),
        "{yaml}"
    );
}

/// A project that names one of the slot's own volumes would be handed the
/// build cache or the harness's sessions. The closed model refuses the
/// prefix; the generator refuses the collision again on the document, so a
/// model built some other way cannot overwrite one either.
#[test]
fn a_project_volume_may_not_take_a_slots_own_name() {
    let mut mounted = plan(Role::Integrator);
    let mut project = nunki::compose::services::ServicesFile::default();
    project.services.insert(
        "db".to_string(),
        nunki::compose::services::ProjectService {
            image: "postgres:16".to_string(),
            ..Default::default()
        },
    );
    project.volumes.insert("nunki-demo-1-harness".to_string());
    mounted.project_services = Some(nunki::compose::services::Lifted::whole(project));
    assert!(matches!(
        generate(&mounted, &dialect()),
        Err(ComposeError::ReservedVolume(name)) if name == "nunki-demo-1-harness"
    ));
}

/// The keys nunki writes on every lifted service, after the rendering.
const FENCE_KEYS: [&str; 7] = [
    "labels",
    "networks",
    "cap_drop",
    "cap_add",
    "security_opt",
    "mem_limit",
    "pids_limit",
];

/// Every lifted service is fenced by nunki, whatever the file says: its
/// own internal network, with no gateway on the host, and no other, every
/// capability dropped and a fixed few given back, no new privilege, a memory
/// and a process bound — and no published port. The firewall joins that
/// network beside the default one, which is how the agent, in its namespace,
/// still reaches the service.
#[test]
fn the_lifted_services_are_fenced_by_nunki() {
    use nunki::compose::services::{Lifted, MEMORY, NETWORK, NO_GATEWAY, PROCESSES};
    let mut plan = plan(Role::Integrator);
    plan.project_services = Some(Lifted::whole(services_file(
        "services:\n  db:\n    image: postgres:16\n    ports: [\"5432:5432\"]\n  \
         cache:\n    image: redis:7\n    ports: [\"127.0.0.1::6379\"]\n",
    )));
    let yaml = generate(&plan, &dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    let strings = |v: &nunki::yaml::Value| -> Vec<String> {
        v.as_sequence()
            .unwrap_or_else(|| panic!("a list: {v:?}\n{yaml}"))
            .iter()
            .map(|s| s.as_str().unwrap().to_string())
            .collect()
    };
    for name in ["db", "cache"] {
        let service = &doc["services"][name];
        assert_eq!(strings(&service["networks"]), vec![NETWORK], "{yaml}");
        assert_eq!(strings(&service["cap_drop"]), vec!["ALL"], "{yaml}");
        assert_eq!(
            strings(&service["cap_add"]),
            // The set measured on Docker Engine 29.8.2: each one needed by at
            // least one of the images in real use, started fresh or again
            // over its data. Named here and not read from the constant, so a
            // change to the set is seen.
            vec!["CHOWN", "DAC_OVERRIDE", "SETGID", "SETUID"],
            "{yaml}"
        );
        assert_eq!(
            strings(&service["security_opt"]),
            vec!["no-new-privileges:true"],
            "{yaml}"
        );
        assert_eq!(service["mem_limit"].as_str(), Some(MEMORY), "{yaml}");
        assert_eq!(
            service["pids_limit"].as_u64(),
            Some(u64::from(PROCESSES)),
            "{yaml}"
        );
        assert!(service["ports"].is_null(), "no port is published: {yaml}");
        assert!(service["network_mode"].is_null(), "{yaml}");
    }
    assert!(!yaml.contains("5432") && !yaml.contains("6379"), "{yaml}");
    assert_eq!(
        doc["networks"][NETWORK]["internal"].as_bool(),
        Some(true),
        "{yaml}"
    );
    assert_eq!(
        doc["networks"][NETWORK]["driver_opts"][NO_GATEWAY.0].as_str(),
        Some(NO_GATEWAY.1),
        "the host has no address on the services' network: {yaml}"
    );
    assert_eq!(
        doc["networks"][NETWORK]["enable_ipv6"].as_bool(),
        Some(false),
        "no IPv6 on the services' network, whatever the daemon's default: {yaml}"
    );
    assert_eq!(doc["networks"].as_mapping().unwrap().len(), 1, "{yaml}");
    assert_eq!(
        strings(&doc["services"][FIREWALL_SERVICE]["networks"]),
        vec!["default", NETWORK],
        "the firewall keeps its way out and joins the services: {yaml}"
    );
    assert!(
        doc["services"][AGENT_SERVICE]["networks"].is_null(),
        "the agent has the firewall's namespace and no network of its own"
    );
}

/// No service lifted, no network: a profile without the project's services
/// is the profile it always was.
#[test]
fn a_profile_lifting_no_service_has_no_services_network() {
    use nunki::compose::services::{Lifted, ServicesFile};
    for project in [None, Some(Lifted::whole(ServicesFile::default()))] {
        let mut plan = plan(Role::Integrator);
        plan.project_services = project;
        let yaml = generate(&plan, &dialect()).unwrap();
        let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
        assert!(doc["networks"].is_null(), "{yaml}");
        assert!(
            doc["services"][FIREWALL_SERVICE]["networks"].is_null(),
            "{yaml}"
        );
    }
}

// --- what nunki writes, the engine reads as written ------------------------------

/// The strings a reader other than nunki's could take for something else,
/// each with the scalar the generated file must hold for it. The first four
/// arrived changed in Docker Compose 5.1.2 when written unquoted (`1_000` as
/// 1000, `0_0` as 0, `1__0` as 10, a date as a timestamp); the others stand
/// for a family each.
fn awkward() -> Vec<(String, String)> {
    let long = format!("{}end", "word ".repeat(45));
    let mut cases: Vec<(String, String)> = [
        "1_000",
        "0_0",
        "1__0",
        "2026-10-13",
        "yes",
        "no",
        "on",
        "off",
        "y",
        "~",
        "null",
        "true",
        "012",
        "0x1F",
        "1e3",
        "1:30",
        "<<",
        "a: b",
        "a #b",
        " lead",
        "trail ",
        "",
    ]
    .iter()
    .map(|s| (s.to_string(), format!("'{s}'")))
    .collect();
    cases.push(("a\nb".to_string(), "\"a\\nb\"".to_string()));
    cases.push((long.clone(), format!("'{long}'")));
    cases
}

/// The names given to a variable, a service and a volume that a YAML 1.1
/// reader would take for a boolean, null or a number.
const AWKWARD_NAMES: [&str; 7] = ["y", "n", "no", "on", "null", "true", "NULL"];

/// A services file holding every awkward string as an environment value
/// (but the empty one, which an environment refuses) and as a command
/// word, and the awkward names, in a service named `yes` mounting volumes
/// named `012` and `1_000`; and the profile nunki generates from it.
fn awkward_profile() -> String {
    let quoted = |s: &str| {
        format!(
            "\"{}\"",
            s.replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
        )
    };
    let mut text = String::from("services:\n  \"yes\":\n    image: x\n    environment:\n");
    for (i, (value, _)) in awkward().iter().enumerate() {
        if !value.is_empty() {
            text.push_str(&format!("      V{i:02}: {}\n", quoted(value)));
        }
    }
    for name in AWKWARD_NAMES {
        text.push_str(&format!("      \"{name}\": x\n"));
    }
    text.push_str("    command:\n");
    for (value, _) in awkward() {
        text.push_str(&format!("      - {}\n", quoted(&value)));
    }
    text.push_str("    volumes: [\"012:/a\", \"1_000:/b\"]\nvolumes:\n  \"012\":\n  \"1_000\":\n");
    let project = nunki::compose::services::ServicesFile::parse(&text).unwrap();
    let mut plan = plan(Role::Integrator);
    plan.project_services = Some(nunki::compose::services::Lifted::whole(project));
    generate(&plan, &dialect()).unwrap()
}

#[test]
fn every_string_the_generated_file_holds_is_one_quoted_scalar_on_its_line() {
    let yaml = awkward_profile();
    // As a list item: the command, word for word and line for line.
    let command: String = awkward()
        .iter()
        .map(|(_, scalar)| format!("    - {scalar}\n"))
        .collect();
    assert!(
        yaml.contains(&format!("    command:\n{command}    environment:\n")),
        "{yaml}"
    );
    // As a value.
    for (i, (value, scalar)) in awkward().iter().enumerate() {
        if !value.is_empty() {
            assert!(
                yaml.contains(&format!("\n      V{i:02}: {scalar}\n")),
                "{yaml}"
            );
        }
    }
    // As a key: a name a reader could take for something else is quoted,
    // a plain one is not.
    for name in AWKWARD_NAMES {
        assert!(
            yaml.contains(&format!("\n      \"{name}\": 'x'\n")),
            "{yaml}"
        );
    }
    assert!(yaml.contains("\n  \"yes\":\n    image: 'x'\n"), "{yaml}");
    assert!(
        yaml.contains("\n  \"012\": null\n  \"1_000\": null\n"),
        "{yaml}"
    );
    // nunki's own strings are quoted the same way, its booleans, numbers and
    // nulls are not, and neither are its plain keys.
    for line in [
        "\n    restart: 'no'\n",
        "\n    init: true\n",
        "\n    pids_limit: 1024\n",
        "\n      retries: 30\n",
        "\n  nunki-demo-1-harness: null\n",
        "\n      com.docker.network.bridge.inhibit_ipv4: 'true'\n",
    ] {
        assert!(yaml.contains(line), "{line:?}\n{yaml}");
    }
    // And what is written reads back as written.
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    let service = &doc["services"]["yes"];
    for (i, (value, _)) in awkward().iter().enumerate() {
        assert_eq!(service["command"][i].as_str(), Some(value.as_str()));
    }
}

fn older(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/older/yaml")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The services file of `tests/fixtures/older/yaml/profile-lifted.yml`,
/// which the previous writer turned into that profile.
const LIFTED: &str = "services:\n  db:\n    image: postgres:16\n    environment:\n      \
    RELEASE: \"2026-10-13\"\n      BUILD: \"1_000\"\n    command: [\"postgres\", \"1_000\", \
    \"yes\"]\n    healthcheck:\n      test: [\"CMD-SHELL\", \"pg_isready\"]\n      retries: 30\n    \
    volumes: [\"dbdata:/var/lib/postgresql/data\"]\nvolumes:\n  dbdata:\n";

/// `services::labels_of_profile` reads the profiles already on disk to
/// decide whether a running service carries an approved label. A profile
/// the previous writer wrote, frozen as it wrote it, gives the labels a
/// profile written today gives.
#[test]
fn a_profile_written_by_the_previous_writer_gives_the_same_labels() {
    use nunki::services::{Approval, Approvals, labels_of_profile};

    let file = nunki::compose::services::ServicesFile::parse(LIFTED).unwrap();
    let approvals = Approvals {
        approved: vec![Approval {
            digest: file.digest(),
            by: "a human".to_string(),
            at: "2026-10-13T00:00:00Z".to_string(),
            rendering: file.render(),
        }],
    };
    let mut lifting = plan(Role::Integrator);
    lifting.project_services = Some(nunki::compose::services::Lifted::whole(file.clone()));
    let today = generate(&lifting, &dialect()).unwrap();
    let before = older("profile-lifted.yml");
    // The defect this writer removes, as the previous one wrote it: the two
    // strings unquoted, which Compose read as 1000 and as a timestamp.
    assert!(before.contains("\n      BUILD: 1_000\n      RELEASE: 2026-10-13\n"));
    assert!(before.contains("\n    - 1_000\n"));
    assert!(today.contains("\n      BUILD: '1_000'\n      RELEASE: '2026-10-13'\n"));
    assert!(today.contains("\n    - '1_000'\n"));

    let dir = tempfile::tempdir().unwrap();
    let labels = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        labels_of_profile(&path, &approvals).unwrap()
    };
    let read_before = labels("before.yml", &before);
    assert_eq!(
        read_before,
        Some(BTreeMap::from([("db".to_string(), file.digest())]))
    );
    assert_eq!(read_before, labels("today.yml", &today));
    // A profile lifting nothing reads as lifting nothing, either way.
    assert_eq!(
        labels("old-golden.yml", &older("system-integrator.yml")),
        None
    );
    assert_eq!(
        labels(
            "golden.yml",
            &generate(&plan(Role::Integrator), &dialect()).unwrap()
        ),
        None
    );
}

mod live_quoting {
    //! What Compose itself reads from what nunki writes. Run by hand:
    //! `cargo test --test compose -- --ignored`, honouring `HQ_COMPOSE`.

    use std::process::Command;

    use super::{AWKWARD_NAMES, awkward, awkward_profile};

    #[test]
    #[ignore = "needs a container engine; run by hand"]
    fn live_compose_reads_every_string_as_nunki_wrote_it() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("profile.yml");
        std::fs::write(&file, awkward_profile()).unwrap();
        let raw = std::env::var("HQ_COMPOSE").unwrap_or_else(|_| "docker compose".to_string());
        let mut words = raw.split_whitespace();
        let program = words.next().expect("HQ_COMPOSE names a program");
        let out = match Command::new(program)
            .args(words)
            .args(["-p", "nunki-quoting", "-f"])
            .arg(&file)
            .args(["config", "--no-interpolate", "--format", "json"])
            .output()
        {
            Ok(out) => out,
            Err(e) => {
                eprintln!("skipped: no {program} to ask ({e})");
                return;
            }
        };
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let read: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let service = &read["services"]["yes"];
        let command: Vec<&str> = service["command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w.as_str().unwrap())
            .collect();
        let written: Vec<String> = awkward().into_iter().map(|(value, _)| value).collect();
        assert_eq!(command, written);
        for (i, (value, _)) in awkward().iter().enumerate() {
            if !value.is_empty() {
                assert_eq!(
                    service["environment"][format!("V{i:02}")].as_str(),
                    Some(value.as_str()),
                    "V{i:02}"
                );
            }
        }
        for name in AWKWARD_NAMES {
            assert_eq!(service["environment"][name].as_str(), Some("x"), "{name}");
        }
        for volume in ["012", "1_000"] {
            assert!(read["volumes"].get(volume).is_some(), "{volume}: {read}");
        }
    }
}

// --- what no mount may expose: the project's home and its forge token -------

/// The project's home in [`plan`], and the token file in it.
const HOME: &str = "/Users/h/.nunki/demo";

/// Where a case of the test below puts its mount in a plan.
type Put = dyn Fn(&mut Plan, PathBuf);

fn exposes_home(plan: &Plan) -> (PathBuf, PathBuf) {
    match generate(plan, &dialect()) {
        Err(ComposeError::ExposesHome { mount, kept }) => (mount, kept),
        other => panic!("not refused as exposing the home: {other:?}"),
    }
}

/// Every source of an agent's bind mount is held to it: the home itself, the
/// token file, or a directory above them is refused, whichever field of the
/// plan carries it, and the refusal names the mount and what it exposes.
#[test]
fn a_bind_mount_of_the_projects_home_or_its_token_is_refused_wherever_it_comes_from() {
    let home = PathBuf::from(HOME);
    let token = home.join(nunki::forge::TOKEN_FILE);
    let at = PathBuf::from("/run/x");
    let cases: Vec<(&str, PathBuf, Box<Put>)> = vec![
        ("tree", home.clone(), Box::new(|p, h| p.tree = h)),
        ("mission", home.clone(), Box::new(|p, h| p.mission_dir = h)),
        (
            "stack script",
            token.clone(),
            Box::new(|p, h| p.stack_scripts.push((h, PathBuf::from("/work/stack/x")))),
        ),
        (
            "credential",
            PathBuf::from("/Users/h/.nunki"),
            Box::new({
                let at = at.clone();
                move |p, h| p.credentials.push((h, at.clone()))
            }),
        ),
        (
            "advisories",
            PathBuf::from("/Users/h"),
            Box::new({
                let at = at.clone();
                move |p, h| p.advisories.push((h, at.clone()))
            }),
        ),
        (
            "secrets",
            token.clone(),
            Box::new(move |p, h| p.secrets = Some((h, at.clone()))),
        ),
    ];
    for (what, source, put) in cases {
        let mut plan = plan(Role::Integrator);
        put(&mut plan, source.clone());
        let (mount, kept) = exposes_home(&plan);
        assert_eq!(mount, source, "{what}");
        // The home first: a mount of it or above it is named as exposing the
        // home, and only the token file itself as exposing the token.
        let named = if source == token { &token } else { &home };
        assert_eq!(&kept, named, "{what}");
        let said = ComposeError::ExposesHome { mount, kept }.to_string();
        assert!(
            said.contains(&source.display().to_string()),
            "{what}: {said}"
        );
    }
}

/// The prober is held to it too: a service nunki writes itself is still a
/// container on the host's files. A named volume is not a host path, and
/// passes.
#[test]
fn a_prober_bind_of_the_projects_home_is_refused_and_a_named_volume_is_not() {
    let prober = |volume: &str| nunki::compose::model::Service {
        image: "nunki/rust:1".to_string(),
        volumes: vec![volume.to_string()],
        ..Default::default()
    };
    let mut plan = plan(Role::Coder);
    plan.prober = Some(prober(&format!("{HOME}:/x:ro")));
    assert_eq!(exposes_home(&plan).0, PathBuf::from(HOME));

    plan.prober = Some(prober("cache:/x"));
    generate(&plan, &dialect()).unwrap();
}

/// What a container does see under the home — its mission folder, the
/// files of it its role writes, the stack's scripts one file at a time, a
/// credential file — is below the home and exposes neither it nor the token:
/// the profile is written, and every one of those mounts is in it.
#[test]
fn the_mounts_from_under_the_home_are_below_it_and_are_written() {
    let plan = plan(Role::Integrator);
    let mounts = agent_mounts(&plan);
    for below in [
        "/Users/h/.nunki/demo/hq/missions/m1:/work/mission:ro",
        "/Users/h/.nunki/demo/stacks/rust/prepush.sh:/work/stack/prepush.sh:ro",
        "/Users/h/.nunki/demo/credentials/db.env:/run/nunki/credentials/db.env:ro",
    ] {
        assert!(mounts.iter().any(|m| m == below), "{below}: {mounts:?}");
    }
    assert!(
        mounts
            .iter()
            .all(|m| !m.starts_with(&format!("{HOME}:")) && !m.contains(nunki::forge::TOKEN_FILE)),
        "{mounts:?}"
    );
}

/// The directory the harness starts in is mounted read-only, and a plan
/// that would start it in the tree, inside it or above it — on either side
/// of the mount — is refused rather than lifted: from there, the tree's own
/// configuration is what the harness reads (SPEC 4.3).
#[test]
fn the_harness_start_directory_is_read_only_and_never_the_tree() {
    let host = PathBuf::from("/Users/h/.nunki/demo/hq/start/slot-1");
    for role in Role::ALL {
        let mut with = plan(role);
        with.start = Some((host.clone(), PathBuf::from("/nunki/start")));
        let doc: nunki::yaml::Value =
            nunki::yaml::from_str(&generate(&with, &dialect()).unwrap()).unwrap();
        let mounts: Vec<&str> = doc["services"][AGENT_SERVICE]["volumes"]
            .as_sequence()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(
            mounts.contains(&"/Users/h/.nunki/demo/hq/start/slot-1:/nunki/start:ro"),
            "{role:?}: {mounts:?}"
        );
        // Without one, no such mount: a profile no harness runs in.
        let doc: nunki::yaml::Value =
            nunki::yaml::from_str(&generate(&plan(role), &dialect()).unwrap()).unwrap();
        let text = format!("{:?}", doc["services"][AGENT_SERVICE]["volumes"]);
        assert!(!text.contains("/nunki/start"), "{text}");
    }

    let refused = |host: &str, at: &str| {
        let mut p = plan(Role::Coder);
        p.start = Some((PathBuf::from(host), PathBuf::from(at)));
        generate(&p, &dialect()).unwrap_err()
    };
    let ok_host = "/Users/h/.nunki/demo/hq/start/slot-1";
    for at in ["/work/tree", "/work/tree/.claude", "/work", "/"] {
        let err = refused(ok_host, at);
        assert!(
            matches!(&err, ComposeError::StartInTree { start, .. } if start == Path::new(at)),
            "{at}: {err:?}"
        );
        assert!(err.to_string().contains("outside the tree"), "{err}");
    }
    for host in [
        "/Users/h/code/demo-slot-1",
        "/Users/h/code/demo-slot-1/start",
        "/Users/h/code",
    ] {
        let err = refused(host, "/nunki/start");
        assert!(
            matches!(&err, ComposeError::StartInTree { start, .. } if start == Path::new(host)),
            "{host}: {err:?}"
        );
    }
    // A sibling whose name only begins like the tree's is not in it.
    let mut sibling = plan(Role::Coder);
    sibling.start = Some((
        PathBuf::from("/Users/h/code/demo-slot-1-start"),
        PathBuf::from("/work/tree-start"),
    ));
    generate(&sibling, &dialect()).unwrap();
    // And a relative source is refused like every other.
    let err = refused("start", "/nunki/start");
    assert!(matches!(err, ComposeError::RelativePath { .. }), "{err:?}");
}
