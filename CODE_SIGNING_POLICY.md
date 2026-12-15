# Code signing policy

> **Status:** EQL Forge has applied to the SignPath Foundation code signing program. Until it is approved, Windows releases are not signed yet.

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

## What gets signed

Only the Windows installer (`EQL Forge_x.y.z_x64-setup.exe`) and the EQL Forge program inside it, built by this repository's [release workflow](.github/workflows/release.yml) on GitHub-hosted runners from the tagged source code. Nothing built anywhere else is signed.

## Team and roles

| Role | Who |
|---|---|
| Authors (committers) | [Loki Rothbrook](https://github.com/LokiRothbrook) |
| Reviewers | [Loki Rothbrook](https://github.com/LokiRothbrook) |
| Approvers | [Loki Rothbrook](https://github.com/LokiRothbrook) |

- Changes from people outside the team (pull requests) are reviewed by a team member before they are merged.
- Every signing request is approved by hand by an approver. Releases are never signed automatically.
- Every team member uses multi-factor authentication for GitHub and SignPath.

## Privacy policy

EQL Forge works with files on your own computer. It doesn't collect, store or send personal data, and it has no analytics or telemetry.

It connects to the internet in these cases only:

- **Update check:** when EQL Forge starts, it asks GitHub (`api.github.com`) for the newest release of this project. Nothing about you or your computer is sent beyond what any web request includes (your IP address, as seen by GitHub). Turn it off in **Settings & Backups → About** ("Check for a new version when EQL Forge starts"). The **Check now** button checks only when you click it, and if there's no new version it asks GitHub once more to tell "up to date" from "no connection".
- **Installing an update:** when you choose **Update now**, the new version is downloaded from this project's GitHub releases.
- **Links you click:** links such as the GitHub page, Report a problem, or Buy me a coffee open in your web browser, and only when you click them.

Your game files, saved UIs, recipes and settings backups stay on your computer. EQL Forge never uploads them anywhere. **Copy details** on an error message only copies text to your clipboard; nothing is sent unless you paste it somewhere yourself. GitHub's handling of requests is covered by the [GitHub Privacy Statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).

### The browser version

The browser version at eqlforge.lokisoft.xyz/create runs entirely in your browser:

- The UI files you pick are read by your browser and never leave your computer. The finished zip is made in your browser too.
- Your unfinished UI and the colors you save are kept in your browser's own storage on this computer, so they're still there next time. Clearing the site's data in your browser removes them.
- Opening the page downloads the page and the EQL Forge engine from the site, like any website. The site has no analytics, ads or tracking cookies. It's hosted by Vercel, which handles the requests your browser makes to load it (see the [Vercel Privacy Policy](https://vercel.com/legal/privacy-policy)).

## Changes to your system

EQL Forge only writes:

- new UI folders in the game's `uifiles` folder;
- the game settings files you choose to change, after backing them up;
- its own settings and backups in your user data folder.

It never changes the game's own UI files. The installer can be removed with the normal uninstaller (Windows **Settings → Apps**).
