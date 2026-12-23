# The app reads the community's data from a file skraft.app publishes

- Status: accepted (2026-12-21; built)
- Design: [Community: news and support](../ui/community.md)

## Context

Skraft is funded by donations through its collective on Open Collective. The app should show
the collective's news on its start page, and ask for support with the tiers and the donors at
hand. Open Collective's GraphQL API is public and allows any origin, but limits requests without
a token to ten per address and per window; its schema changes with the platform; its texts hold
HTML; it cannot tell the app's words for a tier, nor which givers are patrons now.

## Decision

- **The site publishes, the app reads.** A workflow of the site's repository asks Open
  Collective every two hours and at each push of the site, and publishes
  `community/community.json` with the news' and donors' pictures, by GitHub Pages; the app reads
  that file only, at launch every two hours at most, and when the box to support Skraft
  opens.
- **The file is the app's format, not Open Collective's**: plain texts, the tiers with the app's
  keys and their type, the patrons marked, anonymous donors without a name, pictures resized. A
  change at Open Collective changes the script, not the app.
- **The tiers' texts are the app's**, translated in its catalogs, keyed by the site's map of
  Open Collective's tier ids (a slug cannot be chosen there); their amounts are Open
  Collective's.
- **The site is deployed by GitHub Actions** (the Pages source « GitHub Actions »), so the data
  needs no commit.
- **A failure keeps what was there**: the script keeps the live data when Open Collective does
  not answer; the app keeps the last data in its preferences.

## Alternatives considered

- **The app calls Open Collective directly**: simplest, but every user's address goes to a third
  party, an office behind one address reaches the limit, and the app would carry the API's schema
  and its HTML.
- **A scheduled commit of the data to the site's branch**: no change of the Pages settings, but a
  robot's commits in the site's history.
- **The tiers by slug**: Open Collective makes it from the tier's name and lets no one change it;
  a rename would lose the tier's texts.
- **The tiers' texts from Open Collective**: one language only, and the app could not lay them
  out by their meaning.

## Consequences

- The site's repository holds `scripts/community.py`, `community-tiers.json` and the deploy
  workflow; a new tier needs its line in the map and its texts in the catalogs.
- GitHub Pages' soft limit (100 GB a month) is far: a few kilobytes per read, the
  pictures once.
- The app's one way to the network is `system/http.rs`, the update check's too.
