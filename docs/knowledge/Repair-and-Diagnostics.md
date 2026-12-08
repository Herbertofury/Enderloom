# Repair and forensics

[Home](Home.md) / [Checklist](Checklist.md) / [Architecture](Architecture.md) / [Ecosystem](Ecosystem.md) / [Source map](Source-Map.md)

> Fix the causal owner, retain content, and prove the repaired result.

### Root-cause repair workflow

[**FIX-01**](Checklist.md#fix-01) - Attach logs to correct input/run, identify earliest failure, show concise findings, apply scoped fixes and validate; Fix/Fix Issues/View Changes/Undo are real operations.

### Reusable diagnostics adapters

[**FIX-02**](Checklist.md#fix-02) - Version-aware adapter catalog, analyzer selection, shared evidence and auto-provisioning in owned test clones select appropriate tools for crashes, TPS, FPS, memory and loading.

### Crash, linkage, data and configuration repair

[**FIX-03**](Checklist.md#fix-03) - Repair real loader/dependency/Mixin/registration/data/resource/config faults without suppressing diagnostics, wholesale disabling or content deletion.

### Freeze, lock and concurrency forensics

[**FIX-04**](Checklist.md#fix-04) - Correlate threads, dumps, deadlocks/races, locks and runtime phase; repair causal concurrency while preserving semantics, with failing-before/passing-after fixtures.

### Heap and memory-leak diagnosis

[**FIX-05**](Checklist.md#fix-05) - Capture useful allocation/retention/GC evidence, reproduce growth and fix ownership/lifecycle leaks with equivalent-work soak validation.

### Black Box incident timeline

[**FIX-06**](Checklist.md#fix-06) - Owned bounded rolling evidence, meaningful triggers and cross-tool timeline preserve causal context with export/privacy controls; not a hidden perpetual patching watchdog.

### Dependency-safe bisect and reproducer

[**FIX-07**](Checklist.md#fix-07) - Isolate faults using dependency closure, controlled scenarios and delta debugging, retain source content and deliver a working minimized reproduction with provenance.

### Generalized repair knowledge

[**FIX-08**](Checklist.md#fix-08) - Every nontrivial verified fix becomes a scoped reusable transformation/incident recipe with negative regressions, applicability/invalidation and clean replay; no hidden hand-patched outputs.

**[Every linked source clause](Sources-FIX.md)** / **[Source manifest](Source-Map.md)**

## Detailed acceptance from your specifications

Every source task and binding clause has its own tracked entry, rather than disappearing into the heading above.

- [FIX-01 - Root-cause repair workflow](Acceptance-FIX.md#fix-01-details): 47 source details.
- [FIX-02 - Reusable diagnostics adapters](Acceptance-FIX.md#fix-02-details): 26 source details.
- [FIX-03 - Crash, linkage, data and configuration repair](Acceptance-FIX.md#fix-03-details): 109 source details.
- [FIX-04 - Freeze, lock and concurrency forensics](Acceptance-FIX.md#fix-04-details): 36 source details.
- [FIX-05 - Heap and memory-leak diagnosis](Acceptance-FIX.md#fix-05-details): 13 source details.
- [FIX-06 - Black Box incident timeline](Acceptance-FIX.md#fix-06-details): 5 source details.
- [FIX-07 - Dependency-safe bisect and reproducer](Acceptance-FIX.md#fix-07-details): 28 source details.
- [FIX-08 - Generalized repair knowledge](Acceptance-FIX.md#fix-08-details): 8 source details.


### Reading Java memory failures

The native launcher only offers a heap increase when the log identifies Java
heap pressure. Metaspace, native thread exhaustion, direct buffers, and
the JVM array-size limit call for separate inspection. Mixed or unclassified
reports do not offer a heap change. The log can support a next step but
does not identify the root cause of a memory leak.

If Java stops during startup, an initial heap above the maximum or a failed
heap reservation is not an in-game shortage. Check the instance’s launch
settings and any manual overrides for `-Xms` and `-Xmx`, along with available
memory or process limits. The analyzer does not raise the heap for these logs,
even if another supplied record also mentions in-game heap pressure.

[Oracle Java troubleshooting: memory errors](https://docs.oracle.com/en/java/javase/27/troubleshoot/troubleshooting-memory-leaks.html)
· [Java launch options](https://docs.oracle.com/en/java/javase/21/docs/specs/man/java.html)

### Java rejects a launch flag

If Java reports an unrecognized option and says it could not create the VM,
the game has not started. Compare the instance's JVM arguments and selected
Java version with the pack maintainer's instructions. Enderloom does not
change flags or suggest a heap increase for this startup failure. The summary
does not repeat the argument, which may contain a private path or value.

### Java preview-feature errors

If a mod was built with Java preview features, simply installing a newer Java
version will not make it run. Enderloom reports the exact preview release
identified by the log without offering an automatic Java install or changing
launch flags. Use the pack maintainer's documented Java configuration or a
non-preview build of the mod. An ordinary newer-class error can still offer a
Java upgrade when the observed class and runtime versions support that advice.

[Java Virtual Machine Specification: class-file versions and preview features](https://docs.oracle.com/javase/specs/jvms/se21/html/jvms-4.html#jvms-4.1)
