# cdx

This command-line utility is useful for when you want to fix up a CycloneDX
file, usually during a Docker build.

Usage in a Dockerfile:

```Dockerfile
ADD \
  --checksum=sha256:...\
  --unpack=true\
  https://github.com/gapitio/CycloneDX-util/releases/download/vX.Y.Z/cdx.tar.zst\
  .
# ...
RUN ["./cdx", "<command>", "..."]
```

Read [the source](cdx.rs) to get an overview of the available commands.
