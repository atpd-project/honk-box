Internal

- The accepted configuration sources, their digests and the start-up reload policy moved from `honk-core` to `honk-config`.
- The native API admits and activates an operator configuration through interfaces in `honk-adapter`; `honk-core` implements them and `honk-box` passes them in.
