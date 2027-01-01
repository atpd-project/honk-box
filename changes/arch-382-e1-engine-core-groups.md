Changed

- Group 15 of `EngineCore`'s 31 top-level fields into four domain sub-structs (`EngineDns`, `EnginePersistence`, `EngineSubscriptions`, `EngineMutations`), reducing `EngineCore` to 20 top-level fields with behavior and lock ordering unchanged (#382 E1).
