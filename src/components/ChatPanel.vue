<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { agentPresets } from "../defaults";
import type { AgentRunResult, AgentSettings, ChatMessage, ElementContext } from "../types";

const props = defineProps<{
  agent: AgentSettings;
  busy: boolean;
  chatHistory: ChatMessage[];
  selectedElement: ElementContext | null;
  lastRun: AgentRunResult | null;
}>();

const emit = defineEmits<{
  submit: [payload: { instruction: string; agentName: string; agentCommand: string }];
}>();

const instruction = ref("");
const agentName = ref(props.agent.name);
const agentCommand = ref(props.agent.command);

watch(
  () => props.agent,
  (next) => {
    agentName.value = next.name;
    agentCommand.value = next.command;
  },
  { deep: true },
);

const canSubmit = computed(
  () => instruction.value.trim().length > 0 && agentCommand.value.trim().length > 0 && !props.busy,
);

const selectedSummary = computed(() => {
  const element = props.selectedElement;
  if (!element) {
    return "対象要素なし";
  }

  const text =
    element.innerText.length > 48 ? `${element.innerText.slice(0, 48)}...` : element.innerText;
  return `Slide ${element.slideNumber} · <${element.tagName}> · ${text}`;
});

function selectAgent(name: string) {
  agentName.value = name;
  agentCommand.value = agentPresets.find((agent) => agent.name === name)?.command ?? "";
}

function submit() {
  if (!canSubmit.value) {
    return;
  }

  emit("submit", {
    instruction: instruction.value,
    agentName: agentName.value,
    agentCommand: agentCommand.value,
  });
  instruction.value = "";
}

function formatTime(timestamp: string) {
  const numeric = Number(timestamp);
  if (!Number.isFinite(numeric) || numeric <= 0) {
    return timestamp;
  }

  return new Intl.DateTimeFormat("ja-JP", {
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(numeric * 1000));
}
</script>

<template>
  <section class="chat-panel">
    <header class="panel-header">
      <div>
        <p class="eyebrow">Agent</p>
        <h2>チャット</h2>
      </div>
    </header>

    <div class="agent-settings">
      <label>
        <span>エージェント</span>
        <select v-model="agentName" :disabled="busy" @change="selectAgent(agentName)">
          <option
            v-for="agentPreset in agentPresets"
            :key="agentPreset.name"
            :value="agentPreset.name"
          >
            {{ agentPreset.name }}
          </option>
        </select>
      </label>
      <label>
        <span>コマンド</span>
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
    </div>

    <div class="context-chip" :class="{ active: selectedElement }">
      {{ selectedSummary }}
    </div>

    <div class="message-list" aria-label="チャット履歴">
      <article
        v-for="message in chatHistory"
        :key="`${message.timestamp}-${message.role}-${message.content.slice(0, 12)}`"
        class="message"
        :class="message.role"
      >
        <div class="message-meta">
          <span>{{ message.role }}</span>
          <time>{{ formatTime(message.timestamp) }}</time>
        </div>
        <p>{{ message.content }}</p>
        <small v-if="message.context?.changedFiles.length">
          changed: {{ message.context.changedFiles.join(", ") }}
        </small>
      </article>
    </div>

    <details v-if="lastRun" class="run-details" :open="!lastRun.ok">
      <summary>最新実行 · {{ lastRun.ok ? "ok" : "failed" }}</summary>
      <p>{{ lastRun.summary }}</p>
      <p v-if="lastRun.changedFiles.length">変更: {{ lastRun.changedFiles.join(", ") }}</p>
      <pre v-if="lastRun.stdout">{{ lastRun.stdout }}</pre>
      <pre v-if="lastRun.stderr" class="stderr">{{ lastRun.stderr }}</pre>
    </details>

    <form class="chat-form" @submit.prevent="submit">
      <textarea
        v-model="instruction"
        rows="4"
        autocapitalize="off"
        autocorrect="off"
        spellcheck="false"
        :disabled="busy"
        placeholder="例: 選択中の見出しを短くし、より技術発表らしい言い方にしてください。"
      />
      <button class="primary-action" type="submit" :disabled="!canSubmit">送信</button>
    </form>
  </section>
</template>
