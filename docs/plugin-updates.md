# Signed plugin updates

The catalog can check official plugin packages and a plugin-data index at startup and every four hours (`[catalog] auto_update = false` disables this). This fork reads its own repository URLs and trusts only its existing update public key. A catalog package is automatically replaced only if the signed index, package hash, version and permissions all pass. A package requiring additional rights waits for the user; sources added by users are not automatically updated.

The data manifest and its `data.json.minisig` use a separate trusted-comment context (`lunacord-data <serial>`). Each listed file is hashed and rechecked on activation. Missing, unsigned or invalid data leaves the compiled defaults active. This sync does not generate or publish a signed plugin-data bundle; app release signatures do not authorize plugin-data manifests. Never import an unrelated upstream signing key or remove signature validation to make an index load.

Source: `crates/lunacord-catalog/src/{auto,data,signed}.rs`. Related types live in `crates/lunacord-core/src/plugin_data.rs`.
