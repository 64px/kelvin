# 08 · Wake the MCP owner

Candidate only. No session or schema changes. The input reader and worker wake the owner after publishing input and completion. A bounded wait still drives progress, detached jobs and EOF. The existing busy-call grace period stays separate.

Offline baseline on the Mac seat binary dated Dec 12 18:45, StickHub copy, 10 warmups then 500 pairs. Run KELVIN_OFFLINE=1 python3 /tmp/b08_latency_1212.py ~/kelvin-build/target-seat-mac/debug/kelvin ~/kelvin-ref/kicad/demos/stickhub 1000 > /tmp/b08raw1212. Peak RSS 82,853,888 bytes. Cold start 490.46 ms. No-op p50/p95/max 25.12/25.24/30.73 ms, U1 25.15/25.24/37.10. Sending a ping at 3 ms reduced these to 3.82/3.89/25.22 and 3.82/3.89/37.73. All 2,020 tool replies returned result 1. This isolates input waiting externally. It does not measure internal execution or flush separately.

The PC passed eight MCP integration cases and 13 CLI recovery and MCP unit tests. See build-1212.md for the functional checks and worker timing.

13 December at 07:22 UTC. On the idle PC, the debug CLI built at 87a310f38 matched SHA-256 6166e867e8991214d9bdef8794800df8826d380556caa98b6f8b6235f0a0d947. No other build seat held a lock at entry or exit. StickHub, 10 warmups followed by 500 pairs. The no-op took 3.957 ms median, 5.220 ms p95 and 8.746 ms maximum. The U1 lookup took 4.271, 5.694 and 9.306 ms. The no-op fails the strict 5 ms bound. U1 passes 10 ms. Raw samples are in ~/kelvin-build/release-exec/studio/card08-idle-samples.log. The owner accepted the measured 5.220 ms for 0.2.0 on 13 December. The test allows 5,220 µs for the no-op and still requires U1 below 10,000 µs. A second parser variant took 5.624 ms. We dropped that variant before integration.

Set KELVIN_LATENCY_REPORT to a new file to retain all 500 warm samples per call in microseconds. The JSON keys are noop_us and u1_us. The test refuses to overwrite an existing file.
