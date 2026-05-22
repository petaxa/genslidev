<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  createProject,
  openProject,
  readProject,
  runAgent,
  saveDesignTokens,
  startSlidevPreview,
  suggestProjectBaseDirectory,
} from "./api";
import HomeView from "./components/HomeView.vue";
import ProjectSetupView from "./components/ProjectSetupView.vue";
import WorkspaceView from "./components/WorkspaceView.vue";
import type {
  AgentRunResult,
  CreateProjectRequest,
  DesignTokens,
  ElementContext,
  PreviewResult,
  ProjectState,
  RecentProject,
} from "./types";

type ViewMode = "home" | "create" | "workspace";

const recentStorageKey = "genslidev.recentProjects.v1";
const viewMode = ref<ViewMode>("home");
const busy = ref(false);
const appError = ref<string | null>(null);
const defaultBaseDirectory = ref("");
const currentProject = ref<ProjectState | null>(null);
const recentProjects = ref<RecentProject[]>(loadRecentProjects());
const lastRun = ref<AgentRunResult | null>(null);
const preview = ref<PreviewResult | null>(null);
const selectedElement = ref<ElementContext | null>(null);
const activeSlideNumber = ref(1);

const busyText = computed(() => (busy.value ? "処理中です" : "準備完了"));

onMounted(async () => {
  try {
    defaultBaseDirectory.value = await suggestProjectBaseDirectory();
  } catch (error) {
    appError.value = normalizeError(error);
  }
});

async function withBusy(action: () => Promise<void>) {
  busy.value = true;
  appError.value = null;
  try {
    await action();
  } catch (error) {
    appError.value = normalizeError(error);
  } finally {
    busy.value = false;
  }
}

async function handleCreateProject(request: CreateProjectRequest) {
  await withBusy(async () => {
    const project = await createProject(request);
    setProject(project);
  });
}

async function handleOpenProject(projectPath: string) {
  await withBusy(async () => {
    const project = await openProject(projectPath);
    setProject(project);
  });
}

async function handleRefreshProject() {
  if (!currentProject.value) {
    return;
  }

  await withBusy(async () => {
    currentProject.value = await readProject(currentProject.value!.path);
  });
}

async function handleSaveTokens(tokens: DesignTokens) {
  if (!currentProject.value) {
    return;
  }

  await withBusy(async () => {
    currentProject.value = await saveDesignTokens({
      projectPath: currentProject.value!.path,
      designTokens: tokens,
    });
    rememberProject(currentProject.value);
  });
}

async function handleRunAgent(payload: {
  instruction: string;
  agentName: string;
  agentCommand: string;
}) {
  if (!currentProject.value) {
    return;
  }

  await withBusy(async () => {
    const result = await runAgent({
      projectPath: currentProject.value!.path,
      instruction: payload.instruction,
      agentName: payload.agentName,
      agentCommand: payload.agentCommand,
      slideNumber: activeSlideNumber.value,
      selectedElement: selectedElement.value,
      designTokens: currentProject.value!.designTokens,
      chatHistory: currentProject.value!.chatHistory,
    });
    lastRun.value = result;
    currentProject.value = result.project;
    rememberProject(result.project);
  });
}

async function handleStartPreview() {
  if (!currentProject.value) {
    return;
  }

  await withBusy(async () => {
    preview.value = await startSlidevPreview(currentProject.value!.path);
    currentProject.value = {
      ...currentProject.value!,
      previewUrl: preview.value.url,
    };
  });
}

function setProject(project: ProjectState) {
  currentProject.value = project;
  selectedElement.value = null;
  activeSlideNumber.value = 1;
  lastRun.value = null;
  preview.value = project.previewUrl
    ? { url: project.previewUrl, port: readPort(project.previewUrl), logPath: "" }
    : null;
  rememberProject(project);
  viewMode.value = "workspace";
}

function closeProject() {
  currentProject.value = null;
  selectedElement.value = null;
  lastRun.value = null;
  preview.value = null;
  viewMode.value = "home";
}

function rememberProject(project: ProjectState) {
  const nextProject: RecentProject = {
    name: project.name,
    path: project.path,
    lastOpened: new Date().toISOString(),
  };
  const withoutDuplicate = recentProjects.value.filter((item) => item.path !== project.path);
  recentProjects.value = [nextProject, ...withoutDuplicate].slice(0, 8);
  localStorage.setItem(recentStorageKey, JSON.stringify(recentProjects.value));
}

function loadRecentProjects(): RecentProject[] {
  try {
    const raw = localStorage.getItem(recentStorageKey);
    return raw ? JSON.parse(raw) : [];
  } catch {
    return [];
  }
}

function readPort(url: string) {
  try {
    return Number(new URL(url).port);
  } catch {
    return 0;
  }
}

function normalizeError(error: unknown) {
  if (error instanceof Error) {
    return error.message;
  }

  return String(error);
}
</script>

<template>
  <div class="app-shell">
    <header class="app-topbar">
      <div>
        <span class="app-mark">gs</span>
        <span>{{ busyText }}</span>
      </div>
      <span v-if="currentProject">{{ currentProject.path }}</span>
    </header>

    <p v-if="appError" class="app-error" role="alert">
      {{ appError }}
    </p>

    <HomeView
      v-if="viewMode === 'home'"
      :recent-projects="recentProjects"
      :busy="busy"
      @create="viewMode = 'create'"
      @open="handleOpenProject"
    />

    <ProjectSetupView
      v-else-if="viewMode === 'create'"
      :default-base-directory="defaultBaseDirectory"
      :busy="busy"
      @cancel="viewMode = 'home'"
      @create="handleCreateProject"
    />

    <WorkspaceView
      v-else-if="currentProject"
      :project="currentProject"
      :busy="busy"
      :last-run="lastRun"
      :preview="preview"
      @close="closeProject"
      @refresh="handleRefreshProject"
      @start-preview="handleStartPreview"
      @save-tokens="handleSaveTokens"
      @run-agent="handleRunAgent"
      @selection-change="selectedElement = $event"
      @slide-change="activeSlideNumber = $event"
    />
  </div>
</template>

<style>
:root {
  color: #111827;
  background: #eef2f3;
  font-family:
    Inter,
    ui-sans-serif,
    system-ui,
    -apple-system,
    BlinkMacSystemFont,
    "Segoe UI",
    sans-serif;
  font-size: 16px;
  font-synthesis: none;
  line-height: 1.5;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  -webkit-text-size-adjust: 100%;
}

* {
  box-sizing: border-box;
}

body {
  min-width: 320px;
  min-height: 100vh;
  margin: 0;
}

button,
input,
select,
textarea {
  font: inherit;
}

button {
  min-height: 36px;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  color: #172033;
  background: #ffffff;
  cursor: pointer;
}

button:hover:not(:disabled) {
  border-color: #0f766e;
  color: #0f766e;
}

button:disabled {
  cursor: not-allowed;
  opacity: 0.55;
}

input,
select,
textarea {
  width: 100%;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  color: #111827;
  background: #ffffff;
}

input,
select {
  min-height: 38px;
  padding: 0 10px;
}

textarea {
  resize: vertical;
  padding: 10px;
}

label {
  display: grid;
  gap: 6px;
  color: #475569;
  font-size: 0.86rem;
  font-weight: 650;
}

pre {
  max-height: 180px;
  overflow: auto;
  padding: 10px;
  border-radius: 8px;
  background: #101827;
  color: #e5eefb;
  white-space: pre-wrap;
}

.app-shell {
  min-height: 100vh;
}

.app-topbar {
  position: sticky;
  top: 0;
  z-index: 10;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  min-height: 48px;
  padding: 8px 18px;
  border-bottom: 1px solid #d8dee8;
  background: rgba(248, 250, 252, 0.94);
  backdrop-filter: blur(10px);
  color: #475569;
  font-size: 0.82rem;
}

.app-topbar > div {
  display: flex;
  align-items: center;
  gap: 10px;
}

.app-topbar > span {
  overflow: hidden;
  max-width: 58vw;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.app-mark {
  display: inline-grid;
  place-items: center;
  width: 28px;
  height: 28px;
  border-radius: 7px;
  background: #0f766e;
  color: #ffffff;
  font-size: 0.78rem;
  font-weight: 800;
}

.app-error {
  margin: 16px auto 0;
  width: min(1180px, calc(100vw - 32px));
  padding: 12px 14px;
  border: 1px solid #fecaca;
  border-radius: 8px;
  background: #fff1f2;
  color: #9f1239;
}

.eyebrow {
  margin: 0 0 4px;
  color: #64748b;
  font-size: 0.72rem;
  font-weight: 800;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.primary-action {
  border-color: #0f766e;
  background: #0f766e;
  color: #ffffff;
  font-weight: 750;
}

.primary-action:hover:not(:disabled) {
  background: #115e59;
  color: #ffffff;
}

.ghost-button {
  background: transparent;
}

.home-view {
  display: grid;
  grid-template-columns: minmax(280px, 0.9fr) minmax(320px, 1.1fr);
  gap: 28px;
  width: min(1180px, calc(100vw - 32px));
  margin: 0 auto;
  padding: 54px 0;
}

.home-primary {
  align-self: center;
}

.home-primary h1,
.setup-view h1,
.workspace-header h1 {
  margin: 0;
  color: #0f172a;
  line-height: 1.05;
  letter-spacing: 0;
}

.home-primary h1 {
  font-size: clamp(2.4rem, 5vw, 4.6rem);
}

.intro {
  max-width: 650px;
  margin: 18px 0 24px;
  color: #475569;
  font-size: 1.02rem;
}

.home-panel,
.setup-form,
.preview-panel,
.chat-panel,
.token-panel {
  border: 1px solid #d7dee8;
  border-radius: 8px;
  background: #ffffff;
  box-shadow: 0 18px 50px rgba(15, 23, 42, 0.08);
}

.home-panel {
  display: grid;
  gap: 22px;
  padding: 22px;
}

.path-form,
.setup-form,
.token-form {
  display: grid;
  gap: 16px;
}

.path-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 84px;
  gap: 10px;
}

.section-heading,
.panel-header,
.workspace-header,
.preview-controls,
.message-meta,
.workspace-actions,
.toolbar {
  display: flex;
  align-items: center;
}

.section-heading,
.panel-header,
.workspace-header,
.preview-controls {
  justify-content: space-between;
  gap: 12px;
}

.section-heading {
  margin-bottom: 10px;
  color: #0f172a;
  font-weight: 760;
}

.section-heading small,
.project-title small {
  overflow: hidden;
  color: #64748b;
  font-size: 0.78rem;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.recent-list {
  display: grid;
  gap: 8px;
}

.recent-project {
  display: grid;
  height: auto;
  min-height: 58px;
  justify-items: start;
  padding: 9px 10px;
  text-align: left;
}

.recent-project span {
  color: #0f172a;
  font-weight: 700;
}

.recent-project small {
  overflow: hidden;
  width: 100%;
  color: #64748b;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.empty-state {
  margin: 0;
  color: #64748b;
}

.setup-view {
  width: min(960px, calc(100vw - 32px));
  margin: 0 auto;
  padding: 34px 0 48px;
}

.view-header {
  display: flex;
  align-items: end;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 18px;
}

.setup-form {
  padding: 22px;
}

.field-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
}

.field-grid.compact {
  gap: 10px;
}

.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}

.workspace-view {
  width: min(1500px, calc(100vw - 28px));
  margin: 0 auto;
  padding: 18px 0 28px;
}

.workspace-header {
  align-items: flex-start;
  margin-bottom: 12px;
}

.project-title {
  min-width: 0;
}

.workspace-header h1 {
  font-size: 1.55rem;
}

.workspace-actions,
.toolbar {
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 8px;
}

.status-strip {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 12px;
}

.status-strip span,
.context-chip {
  min-height: 28px;
  padding: 5px 9px;
  border: 1px solid #cbd5e1;
  border-radius: 999px;
  background: #f8fafc;
  color: #475569;
  font-size: 0.78rem;
  font-weight: 650;
}

.status-strip.busy span:first-child {
  border-color: #fed7aa;
  background: #fff7ed;
  color: #9a3412;
}

.workspace-grid {
  display: grid;
  grid-template-columns: minmax(420px, 1.55fr) minmax(320px, 0.95fr) minmax(260px, 0.7fr);
  gap: 14px;
  align-items: start;
}

.preview-panel,
.chat-panel,
.token-panel {
  min-width: 0;
  padding: 14px;
}

.panel-header {
  margin-bottom: 12px;
}

.panel-header h2 {
  margin: 0;
  color: #0f172a;
  font-size: 1rem;
  line-height: 1.2;
}

.toolbar button,
.slide-nav button {
  min-width: 38px;
  min-height: 32px;
  padding: 0 10px;
}

.toolbar button.active,
.slide-nav button.active {
  border-color: #0f766e;
  background: #ecfdf5;
  color: #0f766e;
}

.slide-nav {
  display: flex;
  gap: 6px;
  overflow-x: auto;
  padding-bottom: 10px;
}

.inspector-area {
  display: grid;
  gap: 10px;
}

.preview-controls {
  min-height: 38px;
}

.toggle-row {
  display: inline-flex;
  grid-template-columns: none;
  align-items: center;
  gap: 8px;
  color: #334155;
}

.toggle-row input {
  width: 16px;
  min-height: 16px;
}

.slide-canvas {
  position: relative;
  aspect-ratio: 16 / 9;
  overflow: auto;
  padding: var(--preview-spacing);
  border: 1px solid #d7dee8;
  border-radius: var(--preview-radius);
  background: var(--preview-background-color);
  color: var(--preview-text-color);
  font-family: var(--preview-font-family);
  font-size: var(--preview-base-font-size);
}

.slide-number {
  position: absolute;
  top: 12px;
  right: 14px;
  color: #64748b;
  font-size: 0.72rem;
  font-weight: 750;
}

.selectable-block {
  max-width: 88%;
  margin: 0 0 18px;
  border: 1px solid transparent;
  border-radius: var(--preview-radius);
  outline: 0 solid transparent;
  cursor: crosshair;
}

.selectable-block:hover {
  border-color: rgba(15, 118, 110, 0.45);
  background: rgba(15, 118, 110, 0.06);
}

.selectable-block.selected {
  border-color: #c2410c;
  outline: 3px solid rgba(194, 65, 12, 0.2);
  background: rgba(194, 65, 12, 0.06);
}

.slide-heading {
  color: var(--preview-main-color);
  font-size: var(--preview-heading-font-size);
  line-height: 1.04;
  letter-spacing: 0;
}

.slide-paragraph,
.slide-list {
  color: var(--preview-text-color);
}

.slide-list {
  padding-left: 1.2em;
}

.slide-kicker {
  margin-top: var(--preview-spacing);
  color: var(--preview-accent-color);
  font-size: 0.78em;
  font-weight: 800;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.slidev-frame-wrap {
  min-height: 420px;
  border: 1px solid #d7dee8;
  border-radius: 8px;
  overflow: hidden;
  background: #f8fafc;
}

.slidev-frame {
  width: 100%;
  height: 620px;
  border: 0;
}

.preview-empty {
  display: grid;
  place-items: center;
  gap: 12px;
  min-height: 420px;
  padding: 20px;
  color: #64748b;
  text-align: center;
}

.agent-settings,
.token-form {
  display: grid;
  gap: 12px;
}

.context-chip {
  display: block;
  overflow: hidden;
  margin: 12px 0;
  border-radius: 8px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.context-chip.active {
  border-color: #fed7aa;
  background: #fff7ed;
  color: #9a3412;
}

.message-list {
  display: grid;
  gap: 10px;
  max-height: 360px;
  overflow: auto;
  padding-right: 4px;
}

.message {
  padding: 10px;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  background: #f8fafc;
}

.message.user {
  border-color: #bae6fd;
  background: #f0f9ff;
}

.message.assistant {
  border-color: #ccfbf1;
  background: #f0fdfa;
}

.message-meta {
  justify-content: space-between;
  margin-bottom: 6px;
  color: #64748b;
  font-size: 0.74rem;
  font-weight: 800;
  text-transform: uppercase;
}

.message p {
  margin: 0;
  color: #172033;
  white-space: pre-wrap;
}

.message small {
  display: block;
  margin-top: 8px;
  color: #64748b;
}

.run-details {
  margin: 12px 0;
  padding: 10px;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  background: #ffffff;
}

.run-details summary {
  color: #334155;
  cursor: pointer;
  font-weight: 750;
}

.run-details .stderr {
  background: #2a1118;
  color: #fecdd3;
}

.chat-form {
  display: grid;
  gap: 10px;
  margin-top: 12px;
}

.chat-form button {
  justify-self: end;
  min-width: 96px;
}

.color-field {
  grid-template-columns: 84px 42px minmax(0, 1fr);
  align-items: center;
}

.color-field span {
  color: #475569;
}

.color-field input[type="color"] {
  width: 42px;
  min-height: 38px;
  padding: 3px;
}

.full-width {
  width: 100%;
}

@media (max-width: 1180px) {
  .workspace-grid {
    grid-template-columns: minmax(360px, 1fr) minmax(300px, 0.9fr);
  }

  .workspace-token {
    grid-column: 1 / -1;
  }
}

@media (max-width: 860px) {
  .home-view,
  .workspace-grid,
  .field-grid {
    grid-template-columns: 1fr;
  }

  .home-view {
    padding-top: 32px;
  }

  .view-header,
  .workspace-header {
    align-items: stretch;
    flex-direction: column;
  }

  .workspace-actions {
    justify-content: flex-start;
  }

  .slide-canvas {
    min-height: 360px;
    aspect-ratio: auto;
  }
}

@media (max-width: 560px) {
  .path-row,
  .color-field {
    grid-template-columns: 1fr;
  }

  .app-topbar {
    align-items: flex-start;
    flex-direction: column;
  }

  .selectable-block {
    max-width: 100%;
  }
}
</style>
