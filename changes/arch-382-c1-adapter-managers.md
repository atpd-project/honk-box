Changed

- Move the four concrete lifecycle managers out of `honk-adapter`: `CertificateProviderManager` and `ServiceManager` to `honk-service` (`honk_service::manager`), and `HttpClientManager` and `ProviderManager` to `honk-core` (`honk_core::box_runtime::managers`), leaving only contracts and shared types/helpers in `honk-adapter` and removing its unused `parking_lot` dev-dependency (#382 C1).
