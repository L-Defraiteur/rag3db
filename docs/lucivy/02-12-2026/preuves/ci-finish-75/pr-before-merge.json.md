# CI record: pr-before-merge.json

Original SHA256: `3275810cf9ae0db8305590afce4b65836d47905b57a45c822d8dd64f51194643`; 8179 bytes.

```json
{
  "baseRefOid": "d14215e096cca46f9aa11f2201fac1c06ae7dc88",
  "headRefOid": "593928a97c66de45436036741c676784daf6ef7c",
  "isDraft": false,
  "mergeStateStatus": "CLEAN",
  "mergeable": "MERGEABLE",
  "reviewDecision": "",
  "state": "OPEN",
  "statusCheckRollup": [
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:41:01Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723197072",
      "name": "test-default",
      "startedAt": "2026-12-02T19:37:47Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:40:06Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819592082",
      "name": "python linux-x86_64",
      "startedAt": "2026-12-02T19:37:33Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:43:15Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723197306",
      "name": "test-all",
      "startedAt": "2026-12-02T19:40:08Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:39:49Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819672047",
      "name": "python linux-aarch64",
      "startedAt": "2026-12-02T19:37:22Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:41:52Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723196737",
      "name": "test-minimal",
      "startedAt": "2026-12-02T19:38:44Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:40:48Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819593203",
      "name": "python macos-x86_64",
      "startedAt": "2026-12-02T19:37:21Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:49:37Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819694086",
      "name": "python macos-arm64",
      "startedAt": "2026-12-02T19:47:30Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:41:07Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819592713",
      "name": "python windows-x86_64",
      "startedAt": "2026-12-02T19:37:21Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:38:42Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723196308",
      "name": "clippy",
      "startedAt": "2026-12-02T19:37:45Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:37:45Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819693629",
      "name": "python sdist",
      "startedAt": "2026-12-02T19:37:21Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T20:00:38Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723197165",
      "name": "lucivy-core and lucivy-cpp",
      "startedAt": "2026-12-02T19:39:38Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:39:15Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819706640",
      "name": "node linux-x64-gnu",
      "startedAt": "2026-12-02T19:37:20Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:39:35Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819592329",
      "name": "node linux-arm64-gnu",
      "startedAt": "2026-12-02T19:37:22Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T22:08:29Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819590432",
      "name": "node darwin-x64",
      "startedAt": "2026-12-02T22:05:29Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T22:03:26Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819589805",
      "name": "node darwin-arm64",
      "startedAt": "2026-12-02T22:00:27Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:42:06Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819667727",
      "name": "node win32-x64-msvc",
      "startedAt": "2026-12-02T19:37:21Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:41:52Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723197023",
      "name": "ground-truth",
      "startedAt": "2026-12-02T19:39:45Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:39:42Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819695609",
      "name": "wasm (emscripten)",
      "startedAt": "2026-12-02T19:37:20Z",
      "status": "COMPLETED",
      "workflowName": "build"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:40:13Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723197046",
      "name": "thread-spawn-audit",
      "startedAt": "2026-12-02T19:40:07Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:41:20Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723197000",
      "name": "lucivy-python",
      "startedAt": "2026-12-02T19:39:18Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:41:43Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723196892",
      "name": "lucivy-nodejs",
      "startedAt": "2026-12-02T19:40:15Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    },
    {
      "__typename": "CheckRun",
      "completedAt": "2026-12-02T19:41:34Z",
      "conclusion": "SUCCESS",
      "detailsUrl": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994320/job/143723197060",
      "name": "lucivy-cpp",
      "startedAt": "2026-12-02T19:39:51Z",
      "status": "COMPLETED",
      "workflowName": "CI"
    }
  ]
}
```
