# Architecture

Clap selects one-shot or line input. A bounded session supplies recent requests and an optional strategy to a Chat Completions provider. A serial loop validates one registered function per response. Read results return as counts or states. Catalog text stays outside the prompt. One mutation ends execution to prevent duplicate playback. Only local tool evidence reaches stdout.

The adapter probes the pinned version, uses argv and deadlines, and leaves credentials for the model out of child environments. Selection uses in-memory rows or native shuffle. Ctrl+C drops network work and kills a pending CLI child. Cancellation cannot roll back an accepted player operation. No daemon, database, IPC access or decoder.
