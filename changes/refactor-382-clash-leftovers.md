Fixed

- An old `cache.db` that holds a saved Clash mode is now imported and removed on the first start. honk used to keep it and read it again on every start.
- honk no longer deletes an old `cache.db` that also holds the saved choices of another instance (`cache_id`).
