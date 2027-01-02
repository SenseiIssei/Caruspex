# Before and after a release

Status: 1 January 2027, Caruspex 0.42. What to look at for every version, so that the statements in this folder
stay true. The CI does most of it; this list is what remains for a person.

## Before the tag

1. **Everything for this version is merged**: `gh pr list --state open` shows nothing that was not put off on purpose.
   Fixes for security come first; what is not public yet is on the maintainer's own list, not here.
2. **main is green**: Build, Audit and iOS on the commit that gets the tag.
   `gh run list --branch main --limit 10`
3. **Audit of today**, not of last week: `gh workflow run audit.yml`, then look at the result. The tag runs it again
   and publishes nothing when it fails; by then a fix needs a new version. Exceptions that end soon are in
   `tools/audit_exceptions.toml`.
4. **Open alerts**: the Security tab shows no open finding of Dependabot or CodeQL without a decision.
5. **New in this version?** A new way to an adapter, file format, network request, permission, stored data, or
   anything that makes a car do something: is it in [risk-assessment.md](risk-assessment.md)? Do the
   [security page](../site/content/en/security.md) and the [privacy page](../site/content/en/privacy.md) still
   tell the truth?
6. **No release while this is not true**: "Read-only by default" in the row about the car link in
   [risk-assessment.md](risk-assessment.md). Go through every way from the interface and the command line to the
   car: each one only reads, asks before it acts, or is named there with what limits it.
7. **Still free of money?** No price, no advantage for donors, no advertising, no data as a condition for use.
   Otherwise read [scope.md](scope.md) first.
8. **Security fix in it?** The advisory is ready, the change list names it, and the advisory goes public together
   with the release.
9. **The status lines** in this folder name a recent version, after reading the documents again.
10. **Somebody new took part?** Add the name to `CONTRIBUTORS` or `REPORTERS` in `tools/readme_languages.py` and run it.

## After the tag

1. Build and iOS of the tag are green, also **Android release** and **iOS TestFlight**.
2. The release has the packages, `latest.json`, `android.json`, four `.sig` files, `SHA256SUMS`, both provenance bundles and
   one SBOM per platform (five).
3. One download checked like a user would do it ([SECURITY.md](../../SECURITY.md#checking-a-download)).
4. An older installation finds the update and installs it.
5. Once Apple has let the iPhone build through: `py -I tools/testflight_out.py <version> --upload`
   ([ios.md](../ios.md#testflight)). Until then the iPhone app does not mention the version.

## Twice a year

- A newer nightly for the sanitizers in `.github/workflows/build.yml`, with a green run.
- The backup of the updater key and of the Android key exists outside GitHub and can be opened.
- Both copies of the updater's backup key can be read, and signing a test file with it works
  ([incident.md](incident.md)).
- The settings [SECURITY.md](../../SECURITY.md#for-the-maintainer) relies on are still on.
- [scope.md](scope.md) against the current text of the Commission's guidance and FAQ.
- [incident.md](incident.md) read once: do the links and addresses still work?
