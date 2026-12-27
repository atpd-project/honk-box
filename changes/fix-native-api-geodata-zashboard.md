Fixed

- Native API serves `GET /api/v1/geodata` and `POST /api/v1/geodata/update` on both engines, refreshing remote rule-set caches (picked up on next reload), so the dashboard geodata button no longer 404s.
- Userspace Native API serves public `GET /api` discovery in token mode, `GET /api/v1/x-honk/runtime/mode`, and allows PATCH in CORS preflight.
