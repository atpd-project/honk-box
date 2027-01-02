Fixed

- The Docker image builds again. The build could not find its default configuration file, and it downloaded `geoip.dat` and `geosite.dat`, which honk no longer reads.
- Name lookups work while the Docker container runs on a host with systemd-resolved. If you start honk without the repository's `docker-compose.yml`, also mount `/run/systemd/resolve`.
