# Minecraft reference files (local/CI only)

The helper downloads Minecraft Java Edition metadata, the official 26.3 client JAR, and its asset index from Mojang's metadata/CDN. Optional `--assets` downloads and verifies all asset objects.

**Do not commit or redistribute downloaded game files.** `.reference/` is gitignored. The CI workflow uses ephemeral runner storage and does not upload the JAR/assets as artifacts.

Run locally:

```sh
python3 tools/reference/download_minecraft.py
python3 tools/reference/download_minecraft.py --assets
```

Change the version explicitly if needed:

```sh
python3 tools/reference/download_minecraft.py --version 26.3
```
