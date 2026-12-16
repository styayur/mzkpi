# Discovery

mzk owns the sorted scan and two weighted reservoirs. mzkPi keeps eight confirmed references and chooses the policy. It requests zero rows for counts. Only counts and player states return to the model. The agent accepts up to eight read calls per response or one change. Discovery submits the locally selected reference and verifies the confirmed row. The independent --random fast path still uses native shuffle. Only Alpha 2 uses numbered playback. No preference store.

# Architecture

Clap selects one-shot or line input. A bounded session supplies recent requests and an optional strategy to a Chat Completions provider. A serial loop allows bounded read batches or a single playback mutation. Function objects with omitted correlation IDs receive local IDs. Object arguments are normalized before read results return to the model. Plain text is never promoted to a tool call. Read results return as counts or states. Catalog text stays outside the prompt. One mutation ends execution to prevent duplicate playback. Only local tool evidence reaches stdout.

The adapter probes capabilities or a pinned legacy version, uses argv and deadlines, and leaves credentials for the model out of child environments. Selection uses in-memory rows or native shuffle. Ctrl+C drops network work and kills a pending CLI child. Cancellation cannot roll back an accepted player operation. No daemon, database, IPC access or decoder.
