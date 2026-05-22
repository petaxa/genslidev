import { invoke } from "@tauri-apps/api/core";
import type {
  AgentRunResult,
  CreateProjectRequest,
  PreviewResult,
  ProjectState,
  RunAgentRequest,
  SaveDesignTokensRequest,
} from "./types";

function hasTauriRuntime() {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function requireTauriRuntime() {
  if (!hasTauriRuntime()) {
    throw new Error("Tauri runtime is required for filesystem and process operations.");
  }
}

export function suggestProjectBaseDirectory() {
  if (!hasTauriRuntime()) {
    return Promise.resolve("~/Documents/genslidev-projects");
  }

  return invoke<string>("suggest_project_base_directory");
}

export function createProject(request: CreateProjectRequest) {
  requireTauriRuntime();
  return invoke<ProjectState>("create_project", { request });
}

export function openProject(projectPath: string) {
  requireTauriRuntime();
  return invoke<ProjectState>("open_project", { projectPath });
}

export function readProject(projectPath: string) {
  requireTauriRuntime();
  return invoke<ProjectState>("read_project", { projectPath });
}

export function saveDesignTokens(request: SaveDesignTokensRequest) {
  requireTauriRuntime();
  return invoke<ProjectState>("save_design_tokens", { request });
}

export function runAgent(request: RunAgentRequest) {
  requireTauriRuntime();
  return invoke<AgentRunResult>("run_agent", { request });
}

export function startSlidevPreview(projectPath: string) {
  requireTauriRuntime();
  return invoke<PreviewResult>("start_slidev_preview", { projectPath });
}

export function stopSlidevPreview(projectPath?: string) {
  requireTauriRuntime();
  return invoke<void>("stop_slidev_preview", {
    projectPath: projectPath ?? null,
  });
}
