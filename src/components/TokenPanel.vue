<script setup lang="ts">
import { reactive, watch } from "vue";
import type { DesignTokens } from "../types";

const props = defineProps<{
  tokens: DesignTokens;
  busy: boolean;
}>();

const emit = defineEmits<{
  save: [tokens: DesignTokens];
}>();

const draft = reactive<DesignTokens>({ ...props.tokens });

watch(
  () => props.tokens,
  (next) => {
    Object.assign(draft, next);
  },
  { deep: true },
);

function save() {
  emit("save", { ...draft });
}
</script>

<template>
  <section class="token-panel">
    <header class="panel-header">
      <div>
        <p class="eyebrow">Design tokens</p>
        <h2>デザイン</h2>
      </div>
    </header>

    <form class="token-form" @submit.prevent="save">
      <label class="color-field">
        <span>Main</span>
        <input v-model="draft.mainColor" type="color" :disabled="busy" />
        <input
          v-model="draft.mainColor"
          type="text"
          autocapitalize="off"
          autocorrect="off"
          spellcheck="false"
          :disabled="busy"
        />
      </label>
      <label class="color-field">
        <span>Accent</span>
        <input v-model="draft.accentColor" type="color" :disabled="busy" />
        <input
          v-model="draft.accentColor"
          type="text"
          autocapitalize="off"
          autocorrect="off"
          spellcheck="false"
          :disabled="busy"
        />
      </label>
      <label class="color-field">
        <span>Background</span>
        <input v-model="draft.backgroundColor" type="color" :disabled="busy" />
        <input
          v-model="draft.backgroundColor"
          type="text"
          autocapitalize="off"
          autocorrect="off"
          spellcheck="false"
          :disabled="busy"
        />
      </label>
      <label class="color-field">
        <span>Text</span>
        <input v-model="draft.textColor" type="color" :disabled="busy" />
        <input
          v-model="draft.textColor"
          type="text"
          autocapitalize="off"
          autocorrect="off"
          spellcheck="false"
          :disabled="busy"
        />
      </label>

      <label>
        <span>Font family</span>
        <input
          v-model="draft.fontFamily"
          type="text"
          autocapitalize="off"
          autocorrect="off"
          spellcheck="false"
          :disabled="busy"
        />
      </label>
      <div class="field-grid compact">
        <label>
          <span>Base</span>
          <input
            v-model="draft.baseFontSize"
            type="text"
            autocapitalize="off"
            autocorrect="off"
            spellcheck="false"
            :disabled="busy"
          />
        </label>
        <label>
          <span>Heading</span>
          <input
            v-model="draft.headingFontSize"
            type="text"
            autocapitalize="off"
            autocorrect="off"
            spellcheck="false"
            :disabled="busy"
          />
        </label>
      </div>
      <div class="field-grid compact">
        <label>
          <span>Spacing</span>
          <input
            v-model="draft.spacing"
            type="text"
            autocapitalize="off"
            autocorrect="off"
            spellcheck="false"
            :disabled="busy"
          />
        </label>
        <label>
          <span>Radius</span>
          <input
            v-model="draft.radius"
            type="text"
            autocapitalize="off"
            autocorrect="off"
            spellcheck="false"
            :disabled="busy"
          />
        </label>
      </div>

      <button class="primary-action full-width" type="submit" :disabled="busy">保存して反映</button>
    </form>
  </section>
</template>
