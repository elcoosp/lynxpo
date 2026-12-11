# Screenshot goldens (pending first capture)

`scripts/screenshot-check.mjs` boots a simulator, builds and launches
LynxpoHost, captures the first frame, and pixel-diffs it against
`host-launch.png` here (budget: ≤2% differing pixels beyond ±8/channel).

No golden exists yet: this environment has the iOS 26.4 SDK but no
simulator runtime installed. First capture (on a runtime-equipped
machine or CI):

```sh
xcodebuild -downloadPlatform iOS   # once
node scripts/screenshot-check.mjs --update
```

CI then gates regressions via `pnpm check:screenshots` (exit 2 =
environment not ready, exit 1 = visual regression).
