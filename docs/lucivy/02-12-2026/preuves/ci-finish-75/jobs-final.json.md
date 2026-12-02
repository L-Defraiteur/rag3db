# CI record: jobs-final.json

Original SHA256: `8c40a69c6160d5661e387a2a0c6e068af4f911a3072ce6e785881f5a8837290a`; 43826 bytes.

```json
{
  "total_count": 12,
  "jobs": [
    {
      "id": 143819589805,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFDIrQ",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819589805",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819589805",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:25Z",
      "started_at": "2026-12-02T22:00:27Z",
      "completed_at": "2026-12-02T22:03:26Z",
      "name": "node darwin-arm64",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T22:00:27Z",
          "completed_at": "2026-12-02T22:00:29Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T22:00:29Z",
          "completed_at": "2026-12-02T22:00:33Z"
        },
        {
          "name": "Install Rust (container)",
          "status": "completed",
          "conclusion": "skipped",
          "number": 3,
          "started_at": "2026-12-02T22:00:33Z",
          "completed_at": "2026-12-02T22:00:33Z"
        },
        {
          "name": "Install Rust",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T22:00:33Z",
          "completed_at": "2026-12-02T22:00:43Z"
        },
        {
          "name": "Run actions/setup-node@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 5,
          "started_at": "2026-12-02T22:00:43Z",
          "completed_at": "2026-12-02T22:00:44Z"
        },
        {
          "name": "Build the addon",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T22:00:44Z",
          "completed_at": "2026-12-02T22:03:19Z"
        },
        {
          "name": "Smoke test the addon",
          "status": "completed",
          "conclusion": "success",
          "number": 7,
          "started_at": "2026-12-02T22:03:19Z",
          "completed_at": "2026-12-02T22:03:20Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 8,
          "started_at": "2026-12-02T22:03:20Z",
          "completed_at": "2026-12-02T22:03:21Z"
        },
        {
          "name": "Post Run actions/setup-node@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 15,
          "started_at": "2026-12-02T22:03:21Z",
          "completed_at": "2026-12-02T22:03:22Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 16,
          "started_at": "2026-12-02T22:03:22Z",
          "completed_at": "2026-12-02T22:03:23Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 17,
          "started_at": "2026-12-02T22:03:23Z",
          "completed_at": "2026-12-02T22:03:23Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819589805",
      "labels": [
        "macos-latest"
      ],
      "runner_id": 1000030229,
      "runner_name": "GitHub Actions 1000030229",
      "runner_group_id": 0,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819590432,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFDLIA",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819590432",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819590432",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:25Z",
      "started_at": "2026-12-02T22:05:29Z",
      "completed_at": "2026-12-02T22:08:29Z",
      "name": "node darwin-x64",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T22:05:30Z",
          "completed_at": "2026-12-02T22:05:32Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T22:05:32Z",
          "completed_at": "2026-12-02T22:05:36Z"
        },
        {
          "name": "Install Rust (container)",
          "status": "completed",
          "conclusion": "skipped",
          "number": 3,
          "started_at": "2026-12-02T22:05:36Z",
          "completed_at": "2026-12-02T22:05:36Z"
        },
        {
          "name": "Install Rust",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T22:05:36Z",
          "completed_at": "2026-12-02T22:05:48Z"
        },
        {
          "name": "Run actions/setup-node@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 5,
          "started_at": "2026-12-02T22:05:48Z",
          "completed_at": "2026-12-02T22:05:49Z"
        },
        {
          "name": "Build the addon",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T22:05:49Z",
          "completed_at": "2026-12-02T22:08:22Z"
        },
        {
          "name": "Smoke test the addon",
          "status": "completed",
          "conclusion": "skipped",
          "number": 7,
          "started_at": "2026-12-02T22:08:22Z",
          "completed_at": "2026-12-02T22:08:22Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 8,
          "started_at": "2026-12-02T22:08:22Z",
          "completed_at": "2026-12-02T22:08:25Z"
        },
        {
          "name": "Post Run actions/setup-node@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 15,
          "started_at": "2026-12-02T22:08:25Z",
          "completed_at": "2026-12-02T22:08:25Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 16,
          "started_at": "2026-12-02T22:08:25Z",
          "completed_at": "2026-12-02T22:08:25Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 17,
          "started_at": "2026-12-02T22:08:25Z",
          "completed_at": "2026-12-02T22:08:26Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819590432",
      "labels": [
        "macos-latest"
      ],
      "runner_id": 1000030235,
      "runner_name": "GitHub Actions 1000030235",
      "runner_group_id": 0,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819592082,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFDRkg",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819592082",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819592082",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:25Z",
      "started_at": "2026-12-02T19:37:33Z",
      "completed_at": "2026-12-02T19:40:06Z",
      "name": "python linux-x86_64",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:34Z",
          "completed_at": "2026-12-02T19:37:36Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:36Z",
          "completed_at": "2026-12-02T19:37:40Z"
        },
        {
          "name": "Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:37:40Z",
          "completed_at": "2026-12-02T19:37:40Z"
        },
        {
          "name": "Build the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:40Z",
          "completed_at": "2026-12-02T19:39:58Z"
        },
        {
          "name": "Smoke test the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 5,
          "started_at": "2026-12-02T19:39:58Z",
          "completed_at": "2026-12-02T19:40:00Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T19:40:00Z",
          "completed_at": "2026-12-02T19:40:02Z"
        },
        {
          "name": "Post Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 11,
          "started_at": "2026-12-02T19:40:02Z",
          "completed_at": "2026-12-02T19:40:02Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 12,
          "started_at": "2026-12-02T19:40:02Z",
          "completed_at": "2026-12-02T19:40:02Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 13,
          "started_at": "2026-12-02T19:40:02Z",
          "completed_at": "2026-12-02T19:40:02Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819592082",
      "labels": [
        "ubuntu-latest"
      ],
      "runner_id": 1000030102,
      "runner_name": "GitHub Actions 1000030102",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819592329,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFDSiQ",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819592329",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819592329",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:25Z",
      "started_at": "2026-12-02T19:37:22Z",
      "completed_at": "2026-12-02T19:39:35Z",
      "name": "node linux-arm64-gnu",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:23Z",
          "completed_at": "2026-12-02T19:37:25Z"
        },
        {
          "name": "Initialize containers",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:25Z",
          "completed_at": "2026-12-02T19:37:53Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:37:53Z",
          "completed_at": "2026-12-02T19:37:57Z"
        },
        {
          "name": "Install Rust (container)",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:57Z",
          "completed_at": "2026-12-02T19:38:03Z"
        },
        {
          "name": "Install Rust",
          "status": "completed",
          "conclusion": "skipped",
          "number": 5,
          "started_at": "2026-12-02T19:38:03Z",
          "completed_at": "2026-12-02T19:38:03Z"
        },
        {
          "name": "Run actions/setup-node@v4",
          "status": "completed",
          "conclusion": "skipped",
          "number": 6,
          "started_at": "2026-12-02T19:38:03Z",
          "completed_at": "2026-12-02T19:38:03Z"
        },
        {
          "name": "Build the addon",
          "status": "completed",
          "conclusion": "success",
          "number": 7,
          "started_at": "2026-12-02T19:38:03Z",
          "completed_at": "2026-12-02T19:39:30Z"
        },
        {
          "name": "Smoke test the addon",
          "status": "completed",
          "conclusion": "skipped",
          "number": 8,
          "started_at": "2026-12-02T19:39:30Z",
          "completed_at": "2026-12-02T19:39:30Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 9,
          "started_at": "2026-12-02T19:39:30Z",
          "completed_at": "2026-12-02T19:39:32Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 17,
          "started_at": "2026-12-02T19:39:32Z",
          "completed_at": "2026-12-02T19:39:32Z"
        },
        {
          "name": "Stop containers",
          "status": "completed",
          "conclusion": "success",
          "number": 18,
          "started_at": "2026-12-02T19:39:32Z",
          "completed_at": "2026-12-02T19:39:32Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 19,
          "started_at": "2026-12-02T19:39:32Z",
          "completed_at": "2026-12-02T19:39:32Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819592329",
      "labels": [
        "ubuntu-24.04-arm"
      ],
      "runner_id": 1000030093,
      "runner_name": "GitHub Actions 1000030093",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819592713,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFDUCQ",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819592713",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819592713",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:25Z",
      "started_at": "2026-12-02T19:37:21Z",
      "completed_at": "2026-12-02T19:41:07Z",
      "name": "python windows-x86_64",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:21Z",
          "completed_at": "2026-12-02T19:37:23Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:23Z",
          "completed_at": "2026-12-02T19:37:31Z"
        },
        {
          "name": "Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:37:31Z",
          "completed_at": "2026-12-02T19:37:31Z"
        },
        {
          "name": "Build the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:31Z",
          "completed_at": "2026-12-02T19:40:58Z"
        },
        {
          "name": "Smoke test the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 5,
          "started_at": "2026-12-02T19:40:58Z",
          "completed_at": "2026-12-02T19:41:00Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T19:41:00Z",
          "completed_at": "2026-12-02T19:41:03Z"
        },
        {
          "name": "Post Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 11,
          "started_at": "2026-12-02T19:41:03Z",
          "completed_at": "2026-12-02T19:41:03Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 12,
          "started_at": "2026-12-02T19:41:03Z",
          "completed_at": "2026-12-02T19:41:05Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 13,
          "started_at": "2026-12-02T19:41:05Z",
          "completed_at": "2026-12-02T19:41:05Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819592713",
      "labels": [
        "windows-latest"
      ],
      "runner_id": 1000030098,
      "runner_name": "GitHub Actions 1000030098",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819593203,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFDV8w",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819593203",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819593203",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:25Z",
      "started_at": "2026-12-02T19:37:21Z",
      "completed_at": "2026-12-02T19:40:48Z",
      "name": "python macos-x86_64",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:22Z",
          "completed_at": "2026-12-02T19:37:24Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:24Z",
          "completed_at": "2026-12-02T19:37:29Z"
        },
        {
          "name": "Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:37:29Z",
          "completed_at": "2026-12-02T19:37:29Z"
        },
        {
          "name": "Build the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:29Z",
          "completed_at": "2026-12-02T19:40:37Z"
        },
        {
          "name": "Smoke test the wheel",
          "status": "completed",
          "conclusion": "skipped",
          "number": 5,
          "started_at": "2026-12-02T19:40:37Z",
          "completed_at": "2026-12-02T19:40:37Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T19:40:37Z",
          "completed_at": "2026-12-02T19:40:40Z"
        },
        {
          "name": "Post Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 11,
          "started_at": "2026-12-02T19:40:40Z",
          "completed_at": "2026-12-02T19:40:41Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 12,
          "started_at": "2026-12-02T19:40:41Z",
          "completed_at": "2026-12-02T19:40:43Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 13,
          "started_at": "2026-12-02T19:40:43Z",
          "completed_at": "2026-12-02T19:40:45Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819593203",
      "labels": [
        "macos-latest"
      ],
      "runner_id": 1000030095,
      "runner_name": "GitHub Actions 1000030095",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819667727,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFH5Dw",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819667727",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819667727",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:31Z",
      "started_at": "2026-12-02T19:37:21Z",
      "completed_at": "2026-12-02T19:42:06Z",
      "name": "node win32-x64-msvc",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:22Z",
          "completed_at": "2026-12-02T19:37:23Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:23Z",
          "completed_at": "2026-12-02T19:37:32Z"
        },
        {
          "name": "Install Rust (container)",
          "status": "completed",
          "conclusion": "skipped",
          "number": 3,
          "started_at": "2026-12-02T19:37:32Z",
          "completed_at": "2026-12-02T19:37:32Z"
        },
        {
          "name": "Install Rust",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:32Z",
          "completed_at": "2026-12-02T19:37:55Z"
        },
        {
          "name": "Run actions/setup-node@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 5,
          "started_at": "2026-12-02T19:37:55Z",
          "completed_at": "2026-12-02T19:38:00Z"
        },
        {
          "name": "Build the addon",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T19:38:00Z",
          "completed_at": "2026-12-02T19:41:58Z"
        },
        {
          "name": "Smoke test the addon",
          "status": "completed",
          "conclusion": "success",
          "number": 7,
          "started_at": "2026-12-02T19:41:58Z",
          "completed_at": "2026-12-02T19:41:59Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 8,
          "started_at": "2026-12-02T19:41:59Z",
          "completed_at": "2026-12-02T19:42:02Z"
        },
        {
          "name": "Post Run actions/setup-node@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 15,
          "started_at": "2026-12-02T19:42:02Z",
          "completed_at": "2026-12-02T19:42:02Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 16,
          "started_at": "2026-12-02T19:42:02Z",
          "completed_at": "2026-12-02T19:42:04Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 17,
          "started_at": "2026-12-02T19:42:04Z",
          "completed_at": "2026-12-02T19:42:04Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819667727",
      "labels": [
        "windows-latest"
      ],
      "runner_id": 1000030097,
      "runner_name": "GitHub Actions 1000030097",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819672047,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFIJ7w",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819672047",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819672047",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:32Z",
      "started_at": "2026-12-02T19:37:22Z",
      "completed_at": "2026-12-02T19:39:49Z",
      "name": "python linux-aarch64",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:23Z",
          "completed_at": "2026-12-02T19:37:25Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:25Z",
          "completed_at": "2026-12-02T19:37:27Z"
        },
        {
          "name": "Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:37:27Z",
          "completed_at": "2026-12-02T19:37:27Z"
        },
        {
          "name": "Build the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:27Z",
          "completed_at": "2026-12-02T19:39:37Z"
        },
        {
          "name": "Smoke test the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 5,
          "started_at": "2026-12-02T19:39:37Z",
          "completed_at": "2026-12-02T19:39:43Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T19:39:43Z",
          "completed_at": "2026-12-02T19:39:45Z"
        },
        {
          "name": "Post Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 11,
          "started_at": "2026-12-02T19:39:45Z",
          "completed_at": "2026-12-02T19:39:45Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 12,
          "started_at": "2026-12-02T19:39:45Z",
          "completed_at": "2026-12-02T19:39:45Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 13,
          "started_at": "2026-12-02T19:39:45Z",
          "completed_at": "2026-12-02T19:39:45Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819672047",
      "labels": [
        "ubuntu-24.04-arm"
      ],
      "runner_id": 1000030099,
      "runner_name": "GitHub Actions 1000030099",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819693629,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFJePQ",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819693629",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819693629",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:33Z",
      "started_at": "2026-12-02T19:37:21Z",
      "completed_at": "2026-12-02T19:37:45Z",
      "name": "python sdist",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:22Z",
          "completed_at": "2026-12-02T19:37:24Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:24Z",
          "completed_at": "2026-12-02T19:37:28Z"
        },
        {
          "name": "Run PyO3/maturin-action@v1",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:37:28Z",
          "completed_at": "2026-12-02T19:37:39Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:39Z",
          "completed_at": "2026-12-02T19:37:42Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 8,
          "started_at": "2026-12-02T19:37:42Z",
          "completed_at": "2026-12-02T19:37:42Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 9,
          "started_at": "2026-12-02T19:37:42Z",
          "completed_at": "2026-12-02T19:37:42Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819693629",
      "labels": [
        "ubuntu-latest"
      ],
      "runner_id": 1000030100,
      "runner_name": "GitHub Actions 1000030100",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819694086,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFJgBg",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819694086",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819694086",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:33Z",
      "started_at": "2026-12-02T19:47:30Z",
      "completed_at": "2026-12-02T19:49:37Z",
      "name": "python macos-arm64",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:47:30Z",
          "completed_at": "2026-12-02T19:47:32Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:47:32Z",
          "completed_at": "2026-12-02T19:47:36Z"
        },
        {
          "name": "Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:47:36Z",
          "completed_at": "2026-12-02T19:47:36Z"
        },
        {
          "name": "Build the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:47:36Z",
          "completed_at": "2026-12-02T19:49:31Z"
        },
        {
          "name": "Smoke test the wheel",
          "status": "completed",
          "conclusion": "success",
          "number": 5,
          "started_at": "2026-12-02T19:49:31Z",
          "completed_at": "2026-12-02T19:49:32Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T19:49:32Z",
          "completed_at": "2026-12-02T19:49:33Z"
        },
        {
          "name": "Post Run actions/setup-python@v5",
          "status": "completed",
          "conclusion": "success",
          "number": 11,
          "started_at": "2026-12-02T19:49:33Z",
          "completed_at": "2026-12-02T19:49:33Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 12,
          "started_at": "2026-12-02T19:49:33Z",
          "completed_at": "2026-12-02T19:49:34Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 13,
          "started_at": "2026-12-02T19:49:34Z",
          "completed_at": "2026-12-02T19:49:34Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819694086",
      "labels": [
        "macos-latest"
      ],
      "runner_id": 1000030118,
      "runner_name": "GitHub Actions 1000030118",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819695609,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFJl-Q",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819695609",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819695609",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:34Z",
      "started_at": "2026-12-02T19:37:20Z",
      "completed_at": "2026-12-02T19:39:42Z",
      "name": "wasm (emscripten)",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:21Z",
          "completed_at": "2026-12-02T19:37:24Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:24Z",
          "completed_at": "2026-12-02T19:37:30Z"
        },
        {
          "name": "Run mymindstorm/setup-emsdk@v14",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:37:30Z",
          "completed_at": "2026-12-02T19:37:52Z"
        },
        {
          "name": "Run dtolnay/rust-toolchain@nightly",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:52Z",
          "completed_at": "2026-12-02T19:38:04Z"
        },
        {
          "name": "Run Swatinem/rust-cache@v2",
          "status": "completed",
          "conclusion": "success",
          "number": 5,
          "started_at": "2026-12-02T19:38:04Z",
          "completed_at": "2026-12-02T19:38:11Z"
        },
        {
          "name": "Build the wasm package",
          "status": "completed",
          "conclusion": "success",
          "number": 6,
          "started_at": "2026-12-02T19:38:11Z",
          "completed_at": "2026-12-02T19:39:39Z"
        },
        {
          "name": "It has to be a wasm module, not an empty file",
          "status": "completed",
          "conclusion": "success",
          "number": 7,
          "started_at": "2026-12-02T19:39:39Z",
          "completed_at": "2026-12-02T19:39:39Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 8,
          "started_at": "2026-12-02T19:39:39Z",
          "completed_at": "2026-12-02T19:39:40Z"
        },
        {
          "name": "Post Run Swatinem/rust-cache@v2",
          "status": "completed",
          "conclusion": "success",
          "number": 15,
          "started_at": "2026-12-02T19:39:40Z",
          "completed_at": "2026-12-02T19:39:40Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 16,
          "started_at": "2026-12-02T19:39:40Z",
          "completed_at": "2026-12-02T19:39:40Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 17,
          "started_at": "2026-12-02T19:39:40Z",
          "completed_at": "2026-12-02T19:39:41Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819695609",
      "labels": [
        "ubuntu-latest"
      ],
      "runner_id": 1000030101,
      "runner_name": "GitHub Actions 1000030101",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    },
    {
      "id": 143819706640,
      "run_id": 46953994330,
      "workflow_name": "build",
      "head_branch": "cx-lucivy-lazy-writer-resume-20261202",
      "run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/runs/46953994330",
      "run_attempt": 2,
      "node_id": "CR_kwDORK06OM8AAAAhfFKREA",
      "head_sha": "593928a97c66de45436036741c676784daf6ef7c",
      "url": "https://api.github.com/repos/L-Defraiteur/lucivy/actions/jobs/143819706640",
      "html_url": "https://github.com/L-Defraiteur/lucivy/actions/runs/46953994330/job/143819706640",
      "status": "completed",
      "conclusion": "success",
      "created_at": "2026-12-02T22:00:35Z",
      "started_at": "2026-12-02T19:37:20Z",
      "completed_at": "2026-12-02T19:39:15Z",
      "name": "node linux-x64-gnu",
      "steps": [
        {
          "name": "Set up job",
          "status": "completed",
          "conclusion": "success",
          "number": 1,
          "started_at": "2026-12-02T19:37:21Z",
          "completed_at": "2026-12-02T19:37:23Z"
        },
        {
          "name": "Initialize containers",
          "status": "completed",
          "conclusion": "success",
          "number": 2,
          "started_at": "2026-12-02T19:37:23Z",
          "completed_at": "2026-12-02T19:37:47Z"
        },
        {
          "name": "Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 3,
          "started_at": "2026-12-02T19:37:47Z",
          "completed_at": "2026-12-02T19:37:49Z"
        },
        {
          "name": "Install Rust (container)",
          "status": "completed",
          "conclusion": "success",
          "number": 4,
          "started_at": "2026-12-02T19:37:49Z",
          "completed_at": "2026-12-02T19:37:55Z"
        },
        {
          "name": "Install Rust",
          "status": "completed",
          "conclusion": "skipped",
          "number": 5,
          "started_at": "2026-12-02T19:37:55Z",
          "completed_at": "2026-12-02T19:37:55Z"
        },
        {
          "name": "Run actions/setup-node@v4",
          "status": "completed",
          "conclusion": "skipped",
          "number": 6,
          "started_at": "2026-12-02T19:37:55Z",
          "completed_at": "2026-12-02T19:37:55Z"
        },
        {
          "name": "Build the addon",
          "status": "completed",
          "conclusion": "success",
          "number": 7,
          "started_at": "2026-12-02T19:37:55Z",
          "completed_at": "2026-12-02T19:39:10Z"
        },
        {
          "name": "Smoke test the addon",
          "status": "completed",
          "conclusion": "skipped",
          "number": 8,
          "started_at": "2026-12-02T19:39:10Z",
          "completed_at": "2026-12-02T19:39:10Z"
        },
        {
          "name": "Run actions/upload-artifact@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 9,
          "started_at": "2026-12-02T19:39:10Z",
          "completed_at": "2026-12-02T19:39:12Z"
        },
        {
          "name": "Post Run actions/checkout@v4",
          "status": "completed",
          "conclusion": "success",
          "number": 17,
          "started_at": "2026-12-02T19:39:12Z",
          "completed_at": "2026-12-02T19:39:12Z"
        },
        {
          "name": "Stop containers",
          "status": "completed",
          "conclusion": "success",
          "number": 18,
          "started_at": "2026-12-02T19:39:12Z",
          "completed_at": "2026-12-02T19:39:13Z"
        },
        {
          "name": "Complete job",
          "status": "completed",
          "conclusion": "success",
          "number": 19,
          "started_at": "2026-12-02T19:39:13Z",
          "completed_at": "2026-12-02T19:39:13Z"
        }
      ],
      "check_run_url": "https://api.github.com/repos/L-Defraiteur/lucivy/check-runs/143819706640",
      "labels": [
        "ubuntu-latest"
      ],
      "runner_id": 1000030091,
      "runner_name": "GitHub Actions 1000030091",
      "runner_group_id": null,
      "runner_group_name": "GitHub Actions"
    }
  ]
}
```
