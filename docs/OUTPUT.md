# Secondary display verification · 0.3.9

Windows reported 3840 × 2160 at 120 Hz during both 12-second runs. The primary
display stayed at 60 Hz. Each run used six pins and a three-second warm-up.
Only the marked run used Desktop Duplication. The [previous diagnostic run](PRESENTATION.md)
had 11 intervals above 12.5 ms. Different instrumentation and host load limit comparisons.

| Run | Callbacks | Per second | VBlank median ms | Interval median ms | Max ms | Over 12.5 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | 1439 | 119.92 | 8.323 | 8.300 | 16.311 | 6 |
| Marked | 1430 | 119.17 | 8.329 | 8.338 | 50.651 | 10 |

| Scene | Native gaps over 12.5 ms | Marked IDs requested | Seen on output | Unconfirmed |
| --- | ---: | ---: | ---: | ---: |
| Dock | 3 | 475 | 471 | 4 |
| Island expansion | 3 | 476 | 463 | 13 |
| Island pages | 0 | 479 | 469 | 10 |

The reader observed **1403 of 1430** distinct callback IDs.
**27** remain unconfirmed. Windows reported
5 updates containing multiple accumulated frames.

A test-only 96 × 24 strip encodes a sequence number, signature and complement.
The reader maps only this region, decodes the ID and saves timestamps and
counts. Zero means no valid code. Repeated IDs count once. Unconfirmed IDs
can reflect coalesced draws, presentation loss or missed observations.
[Desktop Duplication](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/ns-dxgi1_2-dxgi_outdupl_frame_info)
measures Windows output. Physical panel emission requires an external measurement.

Replay [recorded samples](benchmarks/output-0.3.9) with `python scripts/output-report.py`.
See [release checks](RELEASING.md) to reproduce on hardware.
