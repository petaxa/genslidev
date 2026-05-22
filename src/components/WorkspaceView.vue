<script setup lang="ts">
import { ref } from "vue";
import ChatPanel from "./ChatPanel.vue";
import SlidePreview from "./SlidePreview.vue";
import TokenPanel from "./TokenPanel.vue";
import type {
  AgentRunResult,
  DesignTokens,
  ElementContext,
  PreviewResult,
  ProjectState,
} from "../types";

defineProps<{
  project: ProjectState;
  busy: boolean;
  lastRun: AgentRunResult | null;
  preview: PreviewResult | null;
}>();

const emit = defineEmits<{
  close: [];
  refresh: [];
  startPreview: [];
  saveTokens: [tokens: DesignTokens];
  runAgent: [payload: { instruction: string; agentName: string; agentCommand: string }];
  selectionChange: [element: ElementContext | null];
  slideChange: [slideNumber: number];
}>();

const selectedElement = ref<ElementContext | null>(null);
const activeSlideNumber = ref(1);

function updateSelectedElement(element: ElementContext | null) {
  selectedElement.value = element;
  emit("selectionChange", element);
}

function updateActiveSlide(slideNumber: number) {
  activeSlideNumber.value = slideNumber;
  emit("slideChange", slideNumber);
}
</script>

<template>
  <section class="workspace-view">
    <header class="workspace-header">
      <div class="project-title">
        <p class="eyebrow">Project</p>
        <h1>{{ project.name }}</h1>
        <small>{{ project.path }}</small>
      </div>
      <div class="workspace-actions">
        <button type="button" :disabled="busy" @click="emit('refresh')">再読込</button>
        <button type="button" :disabled="busy" @click="emit('startPreview')">Slidev起動</button>
        <button class="ghost-button" type="button" :disabled="busy" @click="emit('close')">
          閉じる
        </button>
      </div>
    </header>

    <div class="status-strip" :class="{ busy }">
      <span>{{ busy ? "実行中" : "待機中" }}</span>
      <span v-if="preview">Slidev: {{ preview.url }}</span>
      <span v-else>Inspector preview ready</span>
      <span>Slide {{ activeSlideNumber }}</span>
    </div>

    <main class="workspace-grid">
      <SlidePreview
        class="workspace-preview"
        :slides-markdown="project.slidesMarkdown"
        :tokens="project.designTokens"
        :preview-url="project.previewUrl ?? preview?.url ?? null"
        :busy="busy"
        @select-element="updateSelectedElement"
        @update-slide="updateActiveSlide"
        @start-preview="emit('startPreview')"
        @refresh="emit('refresh')"
      />
      <ChatPanel
        class="workspace-chat"
        :agent="project.agent"
        :busy="busy"
        :chat-history="project.chatHistory"
        :selected-element="selectedElement"
        :last-run="lastRun"
        @submit="emit('runAgent', $event)"
      />
      <TokenPanel
        class="workspace-token"
        :tokens="project.designTokens"
        :busy="busy"
        @save="emit('saveTokens', $event)"
      />
    </main>
  </section>
</template>
