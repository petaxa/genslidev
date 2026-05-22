<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { agentPresets, templateOptions } from "../defaults";
import type { CreateProjectRequest } from "../types";

const props = defineProps<{
  defaultBaseDirectory: string;
  busy: boolean;
}>();

const emit = defineEmits<{
  cancel: [];
  create: [request: CreateProjectRequest];
}>();

const projectName = ref("Untitled Deck");
const baseDirectory = ref(props.defaultBaseDirectory);
const initialPrompt = ref("");
const selectedAgent = ref(agentPresets[0].name);
const agentCommand = ref(agentPresets[0].command);
const template = ref(templateOptions[0]);

watch(
  () => props.defaultBaseDirectory,
  (next) => {
    if (!baseDirectory.value.trim()) {
      baseDirectory.value = next;
    }
  },
);

const canCreate = computed(
  () =>
    projectName.value.trim().length > 0 &&
    baseDirectory.value.trim().length > 0 &&
    initialPrompt.value.trim().length > 0 &&
    agentCommand.value.trim().length > 0,
);

function selectAgent(name: string) {
  selectedAgent.value = name;
  agentCommand.value = agentPresets.find((agent) => agent.name === name)?.command ?? "";
}

function submit() {
  if (!canCreate.value) {
    return;
  }

  emit("create", {
    projectName: projectName.value,
    baseDirectory: baseDirectory.value,
    initialPrompt: initialPrompt.value,
    agentName: selectedAgent.value,
    agentCommand: agentCommand.value,
    template: template.value,
  });
}
</script>

<template>
  <section class="setup-view">
    <header class="view-header">
      <div>
        <p class="eyebrow">New Slidev project</p>
        <h1>プロンプトから作成</h1>
      </div>
      <button class="ghost-button" type="button" :disabled="busy" @click="emit('cancel')">
        戻る
      </button>
    </header>

    <form class="setup-form" @submit.prevent="submit">
      <div class="field-grid">
        <label>
          <span>プロジェクト名</span>
          <input
            v-model="projectName"
            type="text"
            autocapitalize="off"
            autocorrect="off"
            spellcheck="false"
            :disabled="busy"
          />
        </label>
        <label>
          <span>保存先ディレクトリ</span>
          <input
            v-model="baseDirectory"
            type="text"
            autocapitalize="off"
            autocorrect="off"
            spellcheck="false"
            :disabled="busy"
          />
        </label>
      </div>

      <label>
        <span>初期プロンプト</span>
        <textarea
          v-model="initialPrompt"
          rows="8"
          autocapitalize="off"
          autocorrect="off"
          spellcheck="false"
          :disabled="busy"
          placeholder="例: 新規SaaSの社内説明会向けに、5枚程度の技術寄りスライドを作ってください。"
        />
      </label>

      <div class="field-grid">
        <label>
          <span>テンプレート</span>
          <select v-model="template" :disabled="busy">
            <option v-for="option in templateOptions" :key="option" :value="option">
              {{ option }}
            </option>
          </select>
        </label>
        <label>
          <span>LLMエージェント</span>
          <select v-model="selectedAgent" :disabled="busy" @change="selectAgent(selectedAgent)">
            <option v-for="agent in agentPresets" :key="agent.name" :value="agent.name">
              {{ agent.name }}
            </option>
          </select>
        </label>
      </div>

      <label>
        <span>エージェントコマンド</span>
        <input
          v-model="agentCommand"
          type="text"
          autocapitalize="off"
          autocorrect="off"
          spellcheck="false"
          :disabled="busy"
          placeholder="codex --ask-for-approval never exec --sandbox workspace-write --skip-git-repo-check -"
        />
      </label>

      <div class="form-actions">
        <button class="ghost-button" type="button" :disabled="busy" @click="emit('cancel')">
          キャンセル
        </button>
        <button class="primary-action" type="submit" :disabled="busy || !canCreate">
          作成する
        </button>
      </div>
    </form>
  </section>
</template>
