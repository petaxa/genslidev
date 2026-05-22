import type { AgentSettings, DesignTokens } from "./types";

export const defaultDesignTokens: DesignTokens = {
  mainColor: "#0f766e",
  accentColor: "#c2410c",
  backgroundColor: "#f8fafc",
  textColor: "#111827",
  fontFamily: "Inter, Avenir, Helvetica, Arial, sans-serif",
  baseFontSize: "18px",
  headingFontSize: "44px",
  spacing: "32px",
  radius: "8px",
};

export const agentPresets: AgentSettings[] = [
  {
    name: "Codex",
    command:
      "codex --ask-for-approval never exec --sandbox workspace-write --skip-git-repo-check -",
  },
  {
    name: "Claude Code",
    command: "claude -p",
  },
  {
    name: "Custom",
    command: "",
  },
];

export const templateOptions = [
  "default",
  "technical briefing",
  "product narrative",
  "research summary",
];
