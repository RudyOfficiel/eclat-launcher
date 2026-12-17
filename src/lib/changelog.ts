import frRaw from "../../release-notes.md?raw";
import enRaw from "../../release-notes.en.md?raw";

export interface ChangelogGroup {
  title: string;
  items: string[];
}

export interface ChangelogRelease {
  version: string;
  groups: ChangelogGroup[];
}

/**
 * Parses the release notes into releases, groups (###) and bullet items (-).
 * Lines that are not headings or bullets are ignored.
 */
export function parseChangelog(raw: string): ChangelogRelease[] {
  const releases: ChangelogRelease[] = [];
  let release: ChangelogRelease | null = null;
  let group: ChangelogGroup | null = null;
  for (const rawLine of raw.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line) continue;
    if (line.startsWith("## ")) {
      const match = line.match(/^##\s+(?:Éclat Launcher\s*)?(\d+\.\d+\.\d+)/);
      if (match) {
        release = { version: match[1], groups: [] };
        releases.push(release);
        group = null;
      } else {
        release = null;
        group = null;
      }
      continue;
    }
    if (!release) continue;
    if (line.startsWith("### ")) {
      group = { title: line.slice(4).trim(), items: [] };
      release.groups.push(group);
      continue;
    }
    if (line.startsWith("- ")) {
      if (!group) {
        group = { title: "", items: [] };
        release.groups.push(group);
      }
      group.items.push(line.slice(2).trim());
    }
  }
  return releases;
}

/** Release notes in the requested language, falling back to French. */
export function changelogReleases(language: string): ChangelogRelease[] {
  const english = parseChangelog(enRaw);
  if (language === "en" && english.length > 0) return english;
  return parseChangelog(frRaw);
}

/** Version of the first (most recent) release note section. */
export function latestChangelogVersion(): string {
  return parseChangelog(frRaw)[0]?.version ?? "";
}
