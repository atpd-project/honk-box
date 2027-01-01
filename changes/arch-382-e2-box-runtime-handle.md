Internal

- The engine reads its attached `BoxRuntime` through one accessor instead of three separate upgrades of the weak link, and tests pin that an unchanged reload still runs while a component is degraded (#382 E2).
