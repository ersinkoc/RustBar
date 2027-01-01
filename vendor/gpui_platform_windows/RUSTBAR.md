# Windows compositor clock

Source [gpui_platform_windows 0.3.0](https://crates.io/crates/gpui_platform_windows/0.3.0), published by the GPUI project under the [Apache 2.0 license](LICENSE-APACHE).

RustBar modifies `src/vsync.rs`, `src/platform.rs`, `src/events.rs`, `src/window.rs` and `src/gpui_platform_windows.rs`. The new `src/frame_probe.rs` module is compiled only with test support. The platform worker queues a single frame message per presentable window. The UI validates the region before drawing and yields between foreground task batches after 2 ms. The Windows 11 backend waits for the compositor clock, retries one short wake and falls back to DWM when the clock is unavailable. The signal thread uses above-normal priority. The fallback handles both performance-counter frequencies and display refresh fractions.

The Cargo patch is local to this checkout. Cargo's registry cache stays unchanged. See [measurements](../../docs/PIPELINE.md).

RustBar 0.3.13 clears the previous Windows system backdrop when changing materials. The frame probe also exposes placement events to visual test builds.
The compositor signal thread uses THREAD_PRIORITY_HIGHEST and waits between ticks. It does not enter the real-time priority class.

In 0.3.14 the foreground queue yields after one millisecond between tasks and services one pending clock tick before paint and input. Filtered message retrieval preserves WM_QUIT for the main loop. Visible windows still check minimization and visibility every tick. A DWM cloak check is refreshed after 32 ms or on each tick while hidden.

In 0.3.15 one pending clock message can run before a foreground task batch. The between-task budget is 500 microseconds. The visual build records foreground, input and dequeue boundaries in a bounded trace without writing to disk during motion.

0.3.16 validates update regions on paint events before checking the draw guard. Compositor clock ticks and visibility notifications no longer consume independent paint invalidations.

0.3.24 lets a single-window event signal run before one queued foreground batch under the same conditions as a queued tick. The UI atomically claims ownership against fallback, drops the window list lock before dispatch and ignores a subsequent stale wake. Input and quit keep their normal ordering.

0.3.25 checks for one pending compositor tick when the standard single-window foreground batch cannot retrieve a clock message yet. After the filtered peek it rechecks the current window and pending bit under the window list lock. The dispatch occurs without that lock. The same atomic exchange gates both deliveries, so the later queued message has no work unless another signal has arrived. Multi-window and event dispatch retain their existing paths.

0.3.26 routes a validated private clock message for a registered GPUI window directly to its normal Rust handler on the UI thread. The window list guard is released before drawing. Input, quit, unknown windows and other messages still follow native dispatch. The existing pending exchange, redraw guard and compositor wait remain in place.

0.3.27 adds an adaptive handoff. A single UI thread advertises readiness only while waiting for either its event or queued messages. The worker uses the event only during this interval. Busy and multi-window delivery use the normal queue. The original pending-bit ownership, next-tick fallback and filtered quit handling remain in place. Use `--queue-clock` to force the queue or `--event-clock` to offer events even outside the wait.

0.3.29 retains a successfully signaled tick for one more compositor period if the UI still advertises an active wait. This avoids transferring a wake that has already been delivered to a thread waiting to resume. A second unclaimed tick forces the ordinary queued fallback. Neither the signal source nor the measurement threshold changes.

0.3.30 requests [HighQoS](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setthreadinformation) on the dedicated VSyncProvider thread after sustained fast compositor wakes. A saturating counter avoids switching for isolated late or early returns. Slow or failed waits return the thread to system policy. This is a best-effort hint and does not guarantee a deadline.

0.3.32 allows an event while the single window is rendering. After the input check, an already offered event can be claimed before entering the kernel wait. Rendering alone does not grant a second period of waiting grace. The queue fallback and exactly-once claim are preserved.

0.3.33 requests the Windows [Playback task](https://learn.microsoft.com/en-us/windows/win32/procthread/multimedia-class-scheduler-service) for the compositor wait worker during sustained high refresh. This is a scheduling hint only. The worker does not access audio devices. Slow waits and thread shutdown release the registration. The clock source and UI policy remain unchanged.

0.3.34 also requests the Playback profile on the application UI thread during sustained rapid dock animation. The motion guard releases it when rendering slows or stops. This is separate from the worker registration counted in the timing probe.

0.3.36 requests AVRT_PRIORITY_HIGH within the existing Playback registration on the dedicated clock worker. If the relative priority request fails, the worker continues on its existing registration. The timing trace records successful requests. The UI thread priority policy and callback threshold are unchanged.

In 0.3.38 an offer made during a draw avoids signaling the auto-reset event
when the UI is outside its wait. The producer's ready-store and waiting-load
pair with the pump's waiting-store and ready-load in sequentially consistent
order. A pending frame still has one consumer and a bounded queue fallback.
