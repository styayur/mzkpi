# Security

Use trusted executables, directories, strategies and endpoints. Use only key_env for model authentication. Never include credentials in URLs, prompts, filenames or skill text. Model calls may cost money. The provider sees requests, selected strategy and read-tool counts or states. Model decisions can change playback. Online playback requires explicit current-turn authorization, --online and a client ID. Local secrets are checked against the request before inference. This cannot detect arbitrary sensitive text. Catalog labels stay out of model requests. CLI arguments may be visible to other processes. No persistent sessions. Cancellation cannot undo a change. Treat output as data.

Enable granite_tools only on a trusted loopback server. It extends the accepted response format to a single strict JSON call array in the content field. Keep user state directories private. The Jamendo lock and deadline contain no user prompts, track labels, audio or credentials.

[Report a vulnerability privately](https://github.com/styayur/mzkpi/security/advisories/new). Security fixes target the [latest stable release](https://github.com/styayur/mzkpi/releases/latest). Include the affected version or commit and a minimal, redacted example. Avoid public logs with sensitive material.
