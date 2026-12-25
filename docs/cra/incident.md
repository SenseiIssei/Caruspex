# When something goes wrong

Status: 25 December 2026, Caruspex 0.33. Steps for the maintainer. Caruspex has no reporting duty today
([scope.md](scope.md)); reporting is voluntary, informing the users is not a question of duty.

## First, always

1. Write down the time you learned of it and what you know. Keep notes with times.
2. Nothing in public issues, pull requests or commit messages until a fix is out.
3. Work in a private advisory: Security tab, **New draft security advisory**. It has its own private fork.
4. Decide which case it is. Two can apply at once.

## A vulnerability was reported

1. Answer in the advisory that it arrived, even without a result.
2. Reproduce it. Which versions, which systems, what can an attacker do? Severity with CVSS.
3. In a dependency? Report it there too, and record it in `tools/audit_exceptions.toml` only if Caruspex is not
   affected.
4. Fix it in the private fork, with a test that fails without the fix.
5. Release only the fix, as a patch version, following [release-checklist.md](release-checklist.md).
6. Publish the advisory with the release: affected and fixed versions, impact, severity, what users should do.
   Ask GitHub for a CVE id. Thank the reporter if they want that.

## A crash or problem report looks like a vulnerability

People do not always know what they found. Do not answer in public and do not copy the report into an issue: open a
private draft advisory with it and go on as above. If it already is a public issue, move what matters into the
draft, delete the details from the issue and say there only that it is being looked at.

## A vulnerability is being exploited, or a release was manipulated

1. **Stop the spread.** Mark a manipulated release as a pre-release or delete its files: `latest.json` follows the
   newest full release. Installed apps look again within six hours.
2. **Tell the users at once**, before the fix is ready: advisory, a note at the top of the README and of the release. What
   to do now, for example unplug the adapter, do not open files from strangers, do not update.
3. Fix and release as above, as fast as possible.
4. **Report it, voluntarily.** ENISA's single reporting platform takes only the mandatory reports of manufacturers
   so far (ENISA FAQ, 17 November 2026). Until that changes write to the national team directly, for Germany
   [CERT-Bund at the BSI](https://www.bsi.bund.de/CERT-Bund/).
5. If Caruspex is ever placed on the market, the deadlines in
   [SECURITY.md](../../SECURITY.md#for-the-maintainer) are mandatory.

## The GitHub account or a workflow was taken over

1. Change the password, end all sessions, check the second factor, tokens, SSH keys, apps and collaborators.
2. Delete the secrets of the repository and of its environments, then treat every key as leaked (next part).
3. Compare the files of the last releases with the build provenance (`gh attestation verify`). What does not match
   is removed.
4. Look through the commits, tags and workflow runs since the last moment you are sure of.

## A signing key is lost or leaked

**Lost** means only that nobody has it any more. **Leaked** means that someone else may have it.

### Updater keys (`CARUSPEX_UPDATER_KEY` and the backup key)

The app installs a package when one of two keys signed it (`PUBLIC_KEYS` in `app/src-tauri/src/update.rs`):

- the **release key** (`PUBLIC_KEY`) signs every release; its private half is the secret `CARUSPEX_UPDATER_KEY`,
- the **backup key** (`BACKUP_PUBLIC_KEY`) signs nothing in normal times; its private half is only offline, with a
  password, never on GitHub.

A thief of either key also needs write access to the releases, because the app only downloads from there.
**Never replace both public keys in one version** as long as one private half is left: installed versions would
refuse it, and `tools/release_assets.py` cannot notice, because it only knows the keys of the new version.

**The release key is lost or leaked**

1. Leaked: delete the secret. Make sure that nobody else has access to the repository.
2. Make a new backup key (below).
3. In `update.rs` the public key of `BACKUP_PUBLIC_KEY` moves to `PUBLIC_KEY`, and the new one becomes
   `BACKUP_PUBLIC_KEY`. The old release key is gone from the app.
4. The private half of the old backup key becomes the secret `CARUSPEX_UPDATER_KEY`. The signing step in
   `.github/workflows/build.yml` passes the fixed password `none`: give it the real one from a secret of its own.
5. Release. Installed versions from 0.32 on know the backup key and take this update as usual. Older ones refuse it and
   have to be **downloaded by hand once**; say so in the release, the README and on the website.
6. Leaked: installed versions trust the old key until they have this update. Publish an advisory that asks for a
   quick update.

**The backup key is lost or leaked**, the release key is fine: make a new one, replace `BACKUP_PUBLIC_KEY` and
release as usual. Nobody has to download anything by hand. Leaked: also publish an advisory, as above.

**Both are lost or leaked**: make two new keys, replace both and release. Every installation has to be downloaded by
hand once; say so everywhere, and in an advisory if a key leaked.

**Making a backup key**, on your own computer, in a terminal that nothing records:

1. `npm --prefix app exec -- tauri signer generate -w <USB stick>/caruspex-backup.key` asks for a password and writes
   the private half and, as `caruspex-backup.key.pub`, the public half. Only the public half goes into `update.rs`.
2. Try it: sign any file with `tauri signer sign -f <key> <file>`, with the password in
   `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
3. Keep the private half on two offline media in different places, and the password apart from them. Without the
   password the key is lost.

### Android key (`CARUSPEX_ANDROID_KEYSTORE`)

1. Leaked: delete the four secrets. A stranger could sign an APK that phones accept as an update, but has to get
   users to install it. Warn them: only from the releases page.
2. Make a new keystore ([android.md](../android.md)) and change the fingerprint in SECURITY.md and in
   `.github/workflows/build.yml` (`APK_CERTIFICATE`).
3. Phones refuse the new APK over the old app. Users have to **save a backup of the garage, uninstall, install
   again, restore it**. Say this in the release before anything else, uninstalling deletes the data.
4. If the old key still exists, `apksigner rotate` can prove the change to Android 9 and newer. This has not been
   tried here.

### App Store Connect key

Revoke it under Users and Access, Integrations, make a new one, replace the secrets of the environment
`app-store`. Look through the uploads and, if needed, revoke the certificate. Installed apps are not affected.

## Afterwards

Write down in the advisory what happened, why it was possible and what changed. Update
[risk-assessment.md](risk-assessment.md) and this page.
