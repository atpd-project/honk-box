Fixed

- The Native API checks the certificate, key and client CA files of inbounds, MASQUE endpoints and certificate providers before it accepts a configuration. A missing file, or a new one outside the entry directory and `data_dir`, is reported instead of written.
- A MASQUE endpoint looks up relative `tls.certificate_path` and `tls.key_path` below `data_dir` first, like the inbounds do.
