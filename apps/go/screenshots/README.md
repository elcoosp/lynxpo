# Screenshot goldens

`scripts/screenshot-check.mjs` boots a simulator, builds and launches
LynxpoHost, captures the first frame, and pixel-diffs it against
`host-launch.png` here (budget: ≤2% differing pixels beyond ±8/channel).

`host-launch.png` was captured locally with the iOS 26.4 simulator
runtime. To recapture:

```sh
xcodebuild -downloadPlatform iOS   # once
node scripts/screenshot-check.mjs --update
```

CI then gates regressions via `pnpm check:screenshots` (exit 2 =
environment not ready, exit 1 = visual regression).
