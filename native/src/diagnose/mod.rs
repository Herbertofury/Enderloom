pub mod redact;

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Fix {
    None,
    OpenModsFolder,
    InstallJava { major: u32 },
    FindContent { query: String },
    RaiseMemory { megabytes: u32 },
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Diagnosis {
    pub id: &'static str,
    pub title: String,
    pub detail: String,
    pub subjects: Vec<String>,
    pub fix: Fix,
}

pub struct Context {
    pub memory: crate::config::MemoryLimits,
    pub total_memory_mb: u64,
}

fn after<'a>(line: &'a str, marker: &str) -> Option<&'a str> {
    line.find(marker).map(|at| &line[at + marker.len()..])
}

fn until<'a>(text: &'a str, stop: &[char]) -> &'a str {
    let text = text.trim_start();
    let end = text.find(stop).unwrap_or(text.len());
    text[..end].trim()
}

fn quoted(text: &str) -> Option<String> {
    let start = text.find('\'')?;
    let rest = &text[start + 1..];
    let end = rest.find('\'')?;
    Some(rest[..end].to_string())
}

// JVMS 4.1: modern class files with minor 65535 use the preview features of
// exactly their major release. This is not equivalent to an ordinary minimum.
fn java_class_version(value: &str) -> Option<(u32, bool)> {
    let value = value.trim_start();
    let end = value
        .find(|ch: char| !ch.is_ascii_digit() && ch != '.')
        .unwrap_or(value.len());
    let raw = &value[..end];
    let token = raw.strip_suffix('.').unwrap_or(raw);
    let (major, minor) = token.split_once('.').unwrap_or((token, "0"));
    let major = major.parse::<u16>().ok()?;
    let minor = minor.parse::<u16>().ok()?;
    if major < 45 || (major >= 56 && minor != 0 && minor != u16::MAX) {
        return None;
    }
    Some((u32::from(major) - 44, major >= 56 && minor == u16::MAX))
}

fn dedupe(mut values: Vec<String>) -> Vec<String> {
    values.sort();
    values.dedup();
    values
}

fn duplicate_mods(lines: &[&str]) -> Option<Diagnosis> {
    let mut subjects = Vec::new();
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if let Some(rest) = after(&lower, "duplicate mod id:") {
            let index = line.len() - rest.len();
            subjects.push(until(&line[index..], &[',', ' ', ')']).to_string());
        } else if lower.contains("duplicate mod") || lower.contains("found duplicate") {
            if let Some(name) = quoted(line) {
                subjects.push(name);
            }
        }
    }
    let subjects = dedupe(subjects.into_iter().filter(|v| !v.is_empty()).collect());
    if subjects.is_empty() {
        return None;
    }
    Some(Diagnosis {
        id: "duplicate-mod",
        title: "The same mod is installed twice".to_string(),
        detail:
            "Two copies of one mod are in the mods folder, usually an old file left behind next to a newer one. Minecraft refuses to start until one is removed."
                .to_string(),
        subjects,
        fix: Fix::OpenModsFolder,
    })
}

fn java_mismatch(lines: &[&str]) -> Option<Diagnosis> {
    let mut ordinary = None;
    for line in lines {
        if !line.contains("UnsupportedClassVersionError") {
            continue;
        }
        let Some((needs, preview)) =
            after(line, "class file version ").and_then(java_class_version)
        else {
            continue;
        };
        let known_runtime = after(line, "class file versions up to ")
            .or_else(|| {
                after(
                    line,
                    "only recognizes preview features for class file version ",
                )
            })
            .and_then(java_class_version)
            .map(|(release, _)| release);
        let not_enabled = after(line, "Preview features are not enabled for ");
        let subject = not_enabled
            .or_else(|| after(line, "UnsupportedClassVersionError: "))
            .map(|rest| until(rest, &[' ']).replace('/', "."))
            .filter(|value| !value.is_empty());
        if preview {
            let detail = if not_enabled.is_some() {
                format!(
                    "The JVM rejected preview features for Java {needs}. Follow this pack’s instructions, or use a non-preview build. Reinstalling Java alone will not enable preview features."
                )
            } else if let Some(actual) = known_runtime {
                format!(
                    "The runtime reported Java {actual}, but this class uses Java {needs} preview features. Preview classes require the exact matching Java release with preview enabled, or a non-preview build of the mod."
                )
            } else {
                format!(
                    "This class requires Java {needs} with preview enabled, not simply a newer Java runtime. Check this pack’s supported configuration or use a non-preview build."
                )
            };
            return Some(Diagnosis {
                id: "java-preview",
                title: format!("This mod uses Java {needs} preview features"),
                detail,
                subjects: subject.into_iter().collect(),
                fix: Fix::None,
            });
        }
        if ordinary.is_none() && known_runtime.is_none_or(|has| has < needs) {
            ordinary = Some(Diagnosis {
                id: "java-version",
                title: format!("This pack needs Java {needs}"),
                detail: match known_runtime {
                    Some(has) => format!(
                        "The instance launched with Java {has}, but its mods were built for Java {needs}."
                    ),
                    None => format!("Its mods were built for Java {needs}."),
                },
                subjects: subject.into_iter().collect(),
                fix: Fix::InstallJava { major: needs },
            });
        }
    }
    ordinary
}

fn missing_dependency(lines: &[&str]) -> Option<Diagnosis> {
    let mut subjects = Vec::new();
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if !(lower.contains("which is missing")
            || lower.contains("missing or unsupported mandatory"))
        {
            continue;
        }
        if let Some(rest) = after(&lower, " of ") {
            let index = line.len() - rest.len();
            let name = until(&line[index..], &[',', '!']).to_string();
            if !name.is_empty() {
                subjects.push(name);
            }
        }
    }
    let subjects = dedupe(subjects);
    if subjects.is_empty() {
        return None;
    }
    let query = subjects.first().cloned().unwrap_or_default();
    Some(Diagnosis {
        id: "missing-dependency",
        title: if subjects.len() == 1 {
            format!("{query} is missing")
        } else {
            format!("{} required mods are missing", subjects.len())
        },
        detail:
            "A mod needs another mod that is not installed. Installing it usually fixes the crash on its own."
                .to_string(),
        subjects,
        fix: Fix::FindContent { query },
    })
}

fn mixin_failure(lines: &[&str]) -> Option<Diagnosis> {
    let mut subjects = Vec::new();
    let mut hit = false;
    for line in lines {
        if line.contains("MixinApplyError")
            || line.contains("Mixin apply failed")
            || line.contains("mixin.injection.throwables")
        {
            hit = true;
            if let Some(rest) = after(line, "Mixin apply failed ") {
                let config = until(rest, &[' ', '-']).to_string();
                let name = config.split('.').next().unwrap_or(&config).to_string();
                if !name.is_empty() {
                    subjects.push(name);
                }
            }
        }
    }
    if !hit {
        return None;
    }
    Some(Diagnosis {
        id: "mixin-failure",
        title: "A mod could not patch the game".to_string(),
        detail:
            "One mod tried to change code that another mod had already changed, or that this Minecraft version no longer has. Updating or removing the mod named below usually clears it."
                .to_string(),
        subjects: dedupe(subjects),
        fix: Fix::None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MemoryEvidence {
    JavaHeap,
    ClassMetadata,
    NativeThreads,
    DirectBuffers,
    ArrayLimit,
    Unspecified,
}

fn memory_evidence(line: &str) -> Option<MemoryEvidence> {
    let (prefix, rest) = line.split_once("OutOfMemoryError")?;
    if prefix
        .chars()
        .last()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
    {
        return None;
    }
    let message = match rest.strip_prefix(':') {
        Some(value) => value.trim(),
        None if rest.trim().is_empty() => return Some(MemoryEvidence::Unspecified),
        None => return None,
    };
    Some(match message {
        "Java heap space" | "GC overhead limit exceeded" => MemoryEvidence::JavaHeap,
        "Metaspace" | "Compressed class space" => MemoryEvidence::ClassMetadata,
        "Requested array size exceeds VM limit" => MemoryEvidence::ArrayLimit,
        m if m.starts_with("unable to create native thread") => MemoryEvidence::NativeThreads,
        m if m == "Direct buffer memory"
            || (m.starts_with("Cannot reserve ") && m.contains("direct buffer memory")) =>
        {
            MemoryEvidence::DirectBuffers
        }
        _ => MemoryEvidence::Unspecified,
    })
}

fn startup_memory_failure(lines: &[&str]) -> Option<Diagnosis> {
    const INITIALIZING: &str = "Error occurred during initialization of VM";
    const INVALID_RANGE: &str =
        "Initial heap size set to a larger value than the maximum heap size";
    const RESERVE: &str = "Could not reserve enough space for ";
    for pair in lines.windows(2) {
        if pair[0].trim() != INITIALIZING {
            continue;
        }
        let message = pair[1].trim();
        let detail = if message == INVALID_RANGE {
            "Java stopped before Minecraft opened because the initial heap exceeded the maximum. Check the instance’s memory settings and any launch overrides for -Xms and -Xmx. Correct the inconsistent values; this is not an in-game heap shortage."
        } else if message.strip_prefix(RESERVE).is_some_and(|rest| {
            rest == "object heap"
                || rest.strip_suffix(" object heap").is_some_and(|size| {
                    size.strip_suffix("KB").is_some_and(|number| {
                        number.bytes().all(|b| b.is_ascii_digit())
                            && number.parse::<u64>().is_ok_and(|n| n > 0)
                    })
                })
        }) {
            "Java could not reserve the requested game heap at startup. Check available memory, process or container limits, and any instance memory overrides before retrying. Increasing the heap is not a supported fix for this log."
        } else {
            continue;
        };
        return Some(Diagnosis {
            id: "java-heap-startup",
            title: "Java could not start with the requested memory".into(),
            detail: detail.into(),
            subjects: Vec::new(),
            fix: Fix::None,
        });
    }
    None
}

fn startup_option_failure(lines: &[&str]) -> Option<Diagnosis> {
    let confirmed = lines.windows(2).any(|pair| {
        let line = pair[0].trim();
        let option = line
            .strip_prefix("Unrecognized VM option '")
            .and_then(|rest| rest.strip_suffix('\''))
            .or_else(|| {
                line.strip_prefix("Unrecognized option: ")
                    .filter(|arg| arg.starts_with('-'))
            });
        // Require the JVM's own startup failure line immediately after the
        // option, not a matching phrase from ordinary pack output or a note.
        option.is_some_and(|arg| !arg.trim().is_empty())
            && pair[1].trim() == "Error: Could not create the Java Virtual Machine."
    });
    confirmed.then(|| Diagnosis {
        id: "java-startup-option",
        title: "Java did not recognize a launch option".into(),
        detail: "Java stopped before Minecraft loaded. Check the JVM arguments and the Java version selected for this instance against the pack's instructions. The log does not prove that the game needs more memory.".into(),
        // An option may contain personal paths or values. Do not repeat it
        // in a summary the user could copy or share.
        subjects: Vec::new(),
        fix: Fix::None,
    })
}

fn out_of_memory(lines: &[&str], context: &Context, startup_failure: bool) -> Option<Diagnosis> {
    let mut matches = lines.iter().filter_map(|line| memory_evidence(line));
    let first = matches.next()?;
    // A mixed or ambiguous report must not trigger a heap-only recommendation.
    let relevant = if first != MemoryEvidence::JavaHeap {
        first
    } else {
        matches
            .find(|kind| *kind != MemoryEvidence::JavaHeap)
            .unwrap_or(first)
    };
    let (detail, fix) = match relevant {
        MemoryEvidence::JavaHeap if startup_failure => (
            "The supplied logs also mention heap pressure, but they include a Java startup error. Check which record belongs to this launch before changing settings.".into(),
            Fix::None,
        ),
        MemoryEvidence::JavaHeap => (
            format!("The log shows Java heap pressure. This instance is capped at {} MB. Increasing the heap may help, but the log does not prove why memory grew.", context.memory.max_mb),
            context.memory.suggested_max_after_oom(context.total_memory_mb)
                .map(|megabytes| Fix::RaiseMemory { megabytes }).unwrap_or(Fix::None),
        ),
        MemoryEvidence::ClassMetadata => ("Java could not allocate class metadata. This is separate from the game heap; inspect loaded classes, mods and metaspace settings.".into(), Fix::None),
        MemoryEvidence::NativeThreads => ("Java could not create a native thread. Inspect system resources and thread counts; a larger game heap is not a supported fix for this log.".into(), Fix::None),
        MemoryEvidence::DirectBuffers => ("Java could not allocate a direct buffer outside the game heap. Review native memory usage before changing the heap.".into(), Fix::None),
        MemoryEvidence::ArrayLimit => ("An allocation exceeded the JVM’s array-size limit. Check the code or mod named in the stack trace; raising the heap does not change that limit.".into(), Fix::None),
        MemoryEvidence::Unspecified => ("The log mentions an out-of-memory error but does not establish heap pressure. Review the preceding errors and stack trace before changing settings.".into(), Fix::None),
    };
    Some(Diagnosis {
        id: "out-of-memory",
        title: "The game ran out of memory".to_string(),
        detail,
        subjects: Vec::new(),
        fix,
    })
}

pub fn analyze(text: &str, context: &Context) -> Vec<Diagnosis> {
    let lines: Vec<&str> = text.lines().collect();
    let startup = startup_memory_failure(&lines);
    let option = startup_option_failure(&lines);
    let memory = out_of_memory(&lines, context, startup.is_some() || option.is_some());
    [
        duplicate_mods(&lines),
        java_mismatch(&lines),
        missing_dependency(&lines),
        startup,
        option,
        memory,
        mixin_failure(&lines),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> Context {
        Context {
            memory: crate::config::MemoryLimits::new(512, 4096).unwrap(),
            total_memory_mb: 16_384,
        }
    }

    #[test]
    fn diagnosed_jvm_options_do_not_leak_or_suggest_heap_changes() {
        let error = "Error: Could not create the Java Virtual Machine.";
        for option in [
            "Unrecognized VM option 'EnderloomInvalid=/synthetic/private-value'",
            "Unrecognized option: -Xenderloomnotarealoption",
        ] {
            let launch = format!("{option}\r\n{error}\r\n");
            let rows = analyze(&launch, &context());
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].id, "java-startup-option");
            assert!(rows[0].subjects.is_empty());
            assert_eq!(rows[0].fix, Fix::None);
            let mixed = format!("java.lang.OutOfMemoryError: Java heap space\n{launch}");
            assert!(
                analyze(&mixed, &context())
                    .iter()
                    .all(|r| r.fix == Fix::None)
            );
        }
        for noise in [
            format!("[INFO] Unrecognized option: -Xanything\n{error}"),
            format!("Unrecognized option: packet-name\n{error}"),
            "Unrecognized VM option 'EnderloomInvalid=/private-value'".into(),
            format!("Unrecognized VM option ''\n{error}"),
        ] {
            assert!(analyze(&noise, &context()).is_empty());
        }
    }

    #[test]
    fn identifies_real_java_startup_memory_failures_without_a_mutating_action() {
        for (message, expected) in [
            (
                "Could not reserve enough space for 4194304KB object heap",
                "could not reserve",
            ),
            (
                "Initial heap size set to a larger value than the maximum heap size",
                "initial heap exceeded",
            ),
            (
                "Could not reserve enough space for object heap",
                "could not reserve",
            ),
        ] {
            let log = format!("Error occurred during initialization of VM\r\n{message}\r\n");
            let rows = analyze(&log, &context());
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].id, "java-heap-startup");
            assert!(rows[0].detail.contains(expected));
            assert_eq!(rows[0].fix, Fix::None);
        }
    }

    #[test]
    fn startup_evidence_suppresses_a_conflicting_heap_increase_only_when_anchored() {
        let heap = "java.lang.OutOfMemoryError: Java heap space";
        for startup in [
            "replayed note: Could not reserve enough space for object heap",
            "Error occurred during initialization of VM\nUnrecognized VM option 'IgnoreMessage'",
            "Error occurred during initialization of VM\nCould not reserve enough space for XXKB object heap",
            "Error occurred during initialization of VM\nCould not reserve enough space for direct buffer",
        ] {
            let rows = analyze(&format!("{startup}\n{heap}"), &context());
            assert_eq!(rows.len(), 1);
            assert!(matches!(rows[0].fix, Fix::RaiseMemory { .. }));
        }
        let combined = format!(
            "{heap}\nError occurred during initialization of VM\nCould not reserve enough space for 4194304KB object heap"
        );
        let rows = analyze(&combined, &context());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, "java-heap-startup");
        assert_eq!(rows[1].id, "out-of-memory");
        assert!(rows.iter().all(|r| r.fix == Fix::None));
    }

    #[test]
    fn names_the_mod_that_appears_twice() {
        let found = analyze("[main/ERROR]: Duplicate mod ID: sodium", &context());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "duplicate-mod");
        assert_eq!(found[0].subjects, vec!["sodium".to_string()]);
        assert_eq!(found[0].fix, Fix::OpenModsFolder);
    }

    #[test]
    fn reads_the_required_java_release_from_the_class_version() {
        let line = "java.lang.UnsupportedClassVersionError: net/example/Mod has been compiled by a more recent version of the Java Runtime (class file version 65.0), this version of the Java Runtime only recognizes class file versions up to 61.0";
        let found = analyze(line, &context());
        assert_eq!(found[0].id, "java-version");
        assert_eq!(found[0].title, "This pack needs Java 21");
        assert!(found[0].detail.contains("Java 17"));
        assert_eq!(found[0].fix, Fix::InstallJava { major: 21 });
    }

    #[test]
    fn same_release_preview_error_does_not_offer_reinstallation() {
        let actual_jdk21 = "java.lang.UnsupportedClassVersionError: Preview features are not enabled for PreviewFixture (class file version 65.65535). Try running with '--enable-preview'";
        let found = analyze(actual_jdk21, &context());
        assert_eq!(found[0].id, "java-preview");
        assert_eq!(found[0].subjects, ["PreviewFixture"]);
        assert!(found[0].title.contains("Java 21"));
        assert_eq!(found[0].fix, Fix::None);
    }

    #[test]
    fn preview_for_another_release_is_not_an_upgrade_recommendation() {
        let actual_jdk21 = "java.lang.UnsupportedClassVersionError: PreviewFixture (class file version 64.65535) was compiled with preview features that are unsupported. This version of the Java Runtime only recognizes preview features for class file version 65.65535";
        let normal = "java.lang.UnsupportedClassVersionError: Plain (class file version 66.0), this version of the Java Runtime only recognizes class file versions up to 65.0";
        let found = analyze(&format!("{normal}\n{actual_jdk21}"), &context());
        assert_eq!(found[0].fix, Fix::None);
        assert!(found[0].title.contains("Java 20"));
        assert!(found[0].detail.contains("reported Java 21"));
    }

    #[test]
    fn invalid_or_contradictory_versions_offer_no_java_install() {
        for line in [
            "UnsupportedClassVersionError: Example (class file version 65.1)",
            "UnsupportedClassVersionError: Example (class file version 80000.0)",
            "UnsupportedClassVersionError: Example (class file version 65.0...)",
            "UnsupportedClassVersionError: Example (class file version 65.0), only recognizes class file versions up to 65.0",
        ] {
            assert!(analyze(line, &context()).is_empty());
        }
    }

    #[test]
    fn picks_the_dependency_out_of_a_fabric_message() {
        let line = "Mod 'Sodium' (sodium) 0.5.3 requires version 0.90.0 or later of fabric-api, which is missing!";
        let found = analyze(line, &context());
        assert_eq!(found[0].id, "missing-dependency");
        assert_eq!(found[0].subjects, vec!["fabric-api".to_string()]);
        assert_eq!(
            found[0].fix,
            Fix::FindContent {
                query: "fabric-api".to_string()
            }
        );
    }

    #[test]
    fn suggests_more_memory_than_the_instance_has() {
        let found = analyze("java.lang.OutOfMemoryError: Java heap space", &context());
        assert_eq!(found[0].id, "out-of-memory");
        assert!(found[0].detail.contains("4096 MB"));
        assert_eq!(found[0].fix, Fix::RaiseMemory { megabytes: 8192 });
    }

    #[test]
    fn does_not_suggest_more_memory_than_the_machine_has() {
        let context = Context {
            memory: crate::config::MemoryLimits::new(512, 4096).unwrap(),
            total_memory_mb: 6144,
        };
        let found = analyze("java.lang.OutOfMemoryError: Java heap space", &context);
        assert_eq!(found[0].fix, Fix::RaiseMemory { megabytes: 6144 });
    }

    #[test]
    fn does_not_offer_heap_growth_for_nonheap_or_unclassified_failures() {
        for (reason, label) in [
            ("Metaspace", "class metadata"),
            ("Compressed class space", "class metadata"),
            (
                "unable to create native thread: system resources exhausted",
                "native thread",
            ),
            ("Direct buffer memory", "direct buffer"),
            (
                "Cannot reserve 128 bytes of direct buffer memory",
                "direct buffer",
            ),
            ("Requested array size exceeds VM limit", "array-size limit"),
            (
                "fixture secret=never-display-this",
                "does not establish heap pressure",
            ),
        ] {
            let found = analyze(&format!("java.lang.OutOfMemoryError: {reason}"), &context());
            assert_eq!(found[0].fix, Fix::None);
            assert!(found[0].detail.contains(label));
            assert!(!found[0].detail.contains("never-display-this"));
        }
    }

    #[test]
    fn handles_unknown_and_mixed_out_of_memory_evidence_conservatively() {
        let fail = analyze(
            "Exception in thread \"render\" java.lang.OutOfMemoryError",
            &context(),
        );
        assert_eq!(fail[0].fix, Fix::None);
        let mixed = analyze(
            "java.lang.OutOfMemoryError: Java heap space\njava.lang.OutOfMemoryError: Metaspace",
            &context(),
        );
        assert_eq!(mixed[0].fix, Fix::None);
        assert!(mixed[0].detail.contains("class metadata"));
        let heap = analyze(
            "java.lang.OutOfMemoryError: GC overhead limit exceeded",
            &context(),
        );
        assert_eq!(heap[0].fix, Fix::RaiseMemory { megabytes: 8192 });
        assert!(analyze("NotOutOfMemoryError: Java heap space", &context()).is_empty());
    }

    #[test]
    fn reports_the_mod_behind_a_failed_mixin() {
        let line = "Mixin apply failed sodium.mixins.json:MixinWorldRenderer -> net.minecraft.Foo";
        let found = analyze(line, &context());
        assert_eq!(found[0].id, "mixin-failure");
        assert_eq!(found[0].subjects, vec!["sodium".to_string()]);
    }

    #[test]
    fn a_clean_log_produces_nothing() {
        let log = "[main/INFO]: Loading 120 mods\n[main/INFO]: Stopping worker threads";
        assert!(analyze(log, &context()).is_empty());
    }
}
