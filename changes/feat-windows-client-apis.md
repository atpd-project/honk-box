Added

- The Windows client release includes the Clash API and the userspace part of the native API. Both stay off until the configuration enables them.
- On Windows, dashboards such as zashboard get live connections, traffic and logs, delay tests, providers and the `external_ui` folder.
- `/traffic` of the userspace engine streams one line per second instead of answering once, as the gateway does.
