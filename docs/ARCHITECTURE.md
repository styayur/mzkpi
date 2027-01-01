# How mzkPi handles a request

## Refinement

Trail navigation and distance changes run before the mzk probe. Player mutations still require the adapter. Commit a wider direction only after success. Each complete group spans up to four checked pages. An oversized group uses the full reservoir. See [Refinement](REFINEMENT.md).

## Wanderlust

Session owns the trail, current cues and recent confirmed rows. trail.rs ranks complete local results, drift.rs chooses a direction and tools.rs alone dispatches machine-v1. No provider receives trail data. See [sampling and limits](WANDERLUST.md).

## Assurance

Parse a complete frame before exposing scoped tools. Validate the proposed operation and entire literal again. A direct request permits an identical search first. Artist follow-ups require shortcuts. The adapter alone may dispatch playback. See [Assurance](ASSURANCE.md). The request loop below also covers legacy clients.

## Request loop

Clap selects one-shot or line input. The first call sends the current request and optional strategy to a Chat Completions provider. Later calls in that turn can include counts or states from read-only tools. A serial loop allows bounded read batches or a single playback mutation. Function objects with omitted correlation IDs receive local IDs. Object arguments are normalized before read results return to the model. The default protocol never promotes text to a tool call. In explicitly selected loopback Granite mode a typed JSON array is the alternate wire format for exactly one scoped function. Arguments pass through the same guards. Catalog text stays outside the prompt. One mutation ends execution to prevent duplicate playback. Only local tool evidence reaches stdout.

The adapter probes capabilities or a pinned legacy version, uses argv and deadlines, and leaves credentials for the model out of child environments. Selection uses in-memory rows or native shuffle. Ctrl+C drops network work and kills a pending CLI child. Cancellation cannot roll back an accepted player operation. No daemon, database, IPC access or decoder.
