# RustBar architecture decisions

Five proposals based on [0.3.42](../../README.md). Local numbers identify files only. The project registry assigns its own identifiers and review status.

In the RustBar project, open **Architecture decisions** and filter by **Proposed**. If a record is missing, choose **Import proposal JSON** and select its file below. Review the paths and checks before saving. Acceptance requires a separate decision. Literal checks flag changes for review. They cannot establish runtime behavior.

## 0001 · Require PC approval for each Drop session

[Proposed · Import JSON](0001-drop-pairing.json)

**Context**

A QR image can be copied. A phone browser may also be unable to inspect a temporary certificate.

**Decision**

Start a listener on the selected private IPv4 address only on request. Use TLS 1.3 and a fresh session certificate. Put a single-use invitation in the URL fragment. Require certificate fingerprint verification on the phone and matching six-digit codes before PC approval.

**Revisit when**

Mobile browser tests block fingerprint verification or persistent device identities are proposed.

## 0002 · Publish inbound files only after a complete transfer

[Proposed · Import JSON](0002-drop-receive.json)

**Context**

A phone controls the suggested name and can disconnect during a write. The destination may already contain a file of that name.

**Decision**

Default to send only. Require a dedicated receive folder. Stream to a temporary file in that folder, sync it, attach Windows zone metadata and publish without replacing an existing file. Recheck cancellation and session state before publication.

**Revisit when**

Support for non-NTFS destinations, resumable uploads or larger files is requested.

## 0003 · Measure callback delays separately from output markers

[Proposed · Import JSON](0003-frame-evidence.json)

**Context**

In the prior run eight callbacks exceeded 12.5 ms. All ten unobserved marker IDs reached paint. A paint event alone cannot establish what appeared on the monitor.

**Decision**

Track callback intervals, paint IDs and decoded output separately. Compare the candidate and baseline at the same refresh rate. Preserve raw runs and replay the report before closing VIS-13.

**Revisit when**

Independent scanout evidence becomes available or the sampling method changes.

## 0004 · Verify the release and retain a checked rollback path

[Proposed · Import JSON](0004-update-integrity.json)

**Context**

Downloads can be interrupted. A process holding the executable open can delay replacement.

**Decision**

Verify signed update metadata and match the executable size and SHA-256 before switching. Validate the previous executable against its recorded hash before rollback. Exercise both directions in an isolated profile.

**Revisit when**

The signing key changes or a new installer takes over executable replacement.

## 0005 · Keep English and Turkish desktop catalogs aligned

[Proposed · Import JSON](0005-desktop-locales.json)

**Context**

Desktop language preferences use catalog indices. Reordering languages could silently change a saved selection.

**Decision**

Keep English first and Turkish second. Embed both desktop catalogs, compare their keys in tests and maintain distinct weekday abbreviations. Use English for release screenshots and documentation.

**Revisit when**

A third language is added or the browser client shares desktop translations.
