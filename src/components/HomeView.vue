<script setup lang="ts">
import { ref } from "vue";
import type { RecentProject } from "../types";

defineProps<{
  recentProjects: RecentProject[];
  busy: boolean;
}>();

const emit = defineEmits<{
  create: [];
  open: [path: string];
}>();

const projectPath = ref("");

function submitOpen() {
  const path = projectPath.value.trim();
  if (path) {
    emit("open", path);
  }
}
</script>

<template>
  <section class="home-view">
    <div class="home-primary">
      <p class="eyebrow">Slidev + LLM workspace</p>
      <h1>genslidev</h1>
      <p class="intro">
        プロンプトからSlidevプロジェクトを起こし、プレビュー、チャット、デザイントークン編集を一つの作業面で扱います。
      </p>
      <button class="primary-action" type="button" :disabled="busy" @click="emit('create')">
        新規プロジェクト
      </button>
    </div>

    <div class="home-panel">
      <form class="path-form" @submit.prevent="submitOpen">
        <label for="project-path">既存プロジェクト</label>
        <div class="path-row">
          <input
            id="project-path"
            v-model="projectPath"
            type="text"
            autocapitalize="off"
            autocorrect="off"
            spellcheck="false"
            placeholder="/path/to/slidev-project"
            :disabled="busy"
          />
          <button type="submit" :disabled="busy || !projectPath.trim()">開く</button>
        </div>
      </form>

      <div class="recent-list" aria-label="最近開いたプロジェクト">
        <div class="section-heading">
          <span>最近</span>
          <small>{{ recentProjects.length }} projects</small>
        </div>
        <button
          v-for="project in recentProjects"
          :key="project.path"
          class="recent-project"
          type="button"
          :disabled="busy"
          @click="emit('open', project.path)"
        >
          <span>{{ project.name }}</span>
          <small>{{ project.path }}</small>
        </button>
        <p v-if="recentProjects.length === 0" class="empty-state">
          まだ履歴はありません。まずは新しいSlidevデッキを作成してください。
        </p>
      </div>
    </div>
  </section>
</template>
