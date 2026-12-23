# When something goes wrong

Status: 23 December 2026, Caruspex 0.31. Steps for the maintainer. Caruspex has no reporting duty today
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

### Updater key (`CARUSPEX_UPDATER_KEY`)

A thief also needs write access to the releases, because the app only downloads from there. The app knows one
public key (`PUBLIC_KEY` in `app/src-tauri/src/update.rs`), so:

1. Leaked: delete the secret. Make sure that nobody else has access to the repository.
2. Make a new pair with `tauri signer generate`, on your own computer, and keep a copy offline.
3. Put the new public key into `update.rs` and the new private key into the secret, then release.
4. Installed versions refuse this release, because it is signed with a key they do not know. They have to be
   **downloaded by hand once**. Say so in the release, the README and on the website, and in an advisory if the
   key leaked.
5. Only if the old key is still there and was not leaked, for a planned change: publish one version signed with
   the old key that already contains the new one, and wait before the next. Whoever skips that version has to
   download by hand. `tools/release_assets.py --key` checks against the old key; the workflow needs a change for it.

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
