<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { parseSlideSections } from "../slides";
import type { DesignTokens, ElementContext, SlideBlock } from "../types";

const props = defineProps<{
  slidesMarkdown: string;
  tokens: DesignTokens;
  previewUrl: string | null;
  busy: boolean;
}>();

const emit = defineEmits<{
  selectElement: [element: ElementContext | null];
  updateSlide: [slideNumber: number];
  startPreview: [];
  refresh: [];
}>();

const sections = computed(() => parseSlideSections(props.slidesMarkdown));
const activeSlideNumber = ref(1);
const activeTab = ref<"inspector" | "slidev">("inspector");
const selectMode = ref(true);
const selectedBlockId = ref<string | null>(null);

const activeSlide = computed(
  () =>
    sections.value.find((section) => section.slideNumber === activeSlideNumber.value) ??
    sections.value[0],
);

const tokenStyle = computed(() => ({
  "--preview-main-color": props.tokens.mainColor,
  "--preview-accent-color": props.tokens.accentColor,
  "--preview-background-color": props.tokens.backgroundColor,
  "--preview-text-color": props.tokens.textColor,
  "--preview-font-family": props.tokens.fontFamily,
  "--preview-base-font-size": props.tokens.baseFontSize,
  "--preview-heading-font-size": props.tokens.headingFontSize,
  "--preview-spacing": props.tokens.spacing,
  "--preview-radius": props.tokens.radius,
}));

watch(
  sections,
  (next) => {
    if (!next.some((section) => section.slideNumber === activeSlideNumber.value)) {
      activeSlideNumber.value = next[0]?.slideNumber ?? 1;
    }
  },
  { immediate: true },
);

watch(activeSlideNumber, (slideNumber) => {
  emit("updateSlide", slideNumber);
});

function changeSlide(slideNumber: number) {
  activeSlideNumber.value = slideNumber;
  selectedBlockId.value = null;
  emit("selectElement", null);
}

function selectBlock(event: MouseEvent, block: SlideBlock) {
  if (!selectMode.value) {
    return;
  }

  const target = event.currentTarget;
  if (!(target instanceof HTMLElement)) {
    return;
  }

  const rect = target.getBoundingClientRect();
  selectedBlockId.value = block.id;
  emit("selectElement", {
    slideNumber: activeSlideNumber.value,
    tagName: target.tagName.toLowerCase(),
    id: target.id || null,
    className: target.className || null,
    innerText: target.innerText.trim(),
    outerHtml: target.outerHTML.slice(0, 4000),
    rect: {
      x: rect.x,
      y: rect.y,
      width: rect.width,
      height: rect.height,
    },
    source: {
      path: "slides.md",
      line: block.line,
    },
  });
}
</script>

<template>
  <section class="preview-panel">
    <header class="panel-header">
      <div>
        <p class="eyebrow">Preview</p>
        <h2>スライド確認</h2>
      </div>
      <div class="toolbar">
        <button
          type="button"
          :class="{ active: activeTab === 'inspector' }"
          @click="activeTab = 'inspector'"
        >
          Inspector
        </button>
        <button
          type="button"
          :class="{ active: activeTab === 'slidev' }"
          @click="activeTab = 'slidev'"
        >
          Slidev
        </button>
      </div>
    </header>

    <div class="slide-nav" aria-label="スライド一覧">
      <button
        v-for="section in sections"
        :key="section.slideNumber"
        type="button"
        :class="{ active: section.slideNumber === activeSlideNumber }"
        @click="changeSlide(section.slideNumber)"
      >
        {{ section.slideNumber }}
      </button>
    </div>

    <div v-if="activeTab === 'inspector'" class="inspector-area">
      <div class="preview-controls">
        <label class="toggle-row">
          <input v-model="selectMode" type="checkbox" />
          <span>要素選択</span>
        </label>
        <button type="button" :disabled="busy" @click="emit('refresh')">更新</button>
      </div>

      <article v-if="activeSlide" class="slide-canvas" :style="tokenStyle">
        <div class="slide-number">Slide {{ activeSlide.slideNumber }}</div>
        <template v-for="block in activeSlide.blocks" :key="block.id">
          <component
            :is="`h${block.level}`"
            v-if="block.kind === 'heading'"
            class="selectable-block slide-heading"
            :class="{ selected: selectedBlockId === block.id }"
            @click="selectBlock($event, block)"
          >
            {{ block.text }}
          </component>

          <p
            v-else-if="block.kind === 'paragraph'"
            class="selectable-block slide-paragraph"
            :class="{ selected: selectedBlockId === block.id }"
            @click="selectBlock($event, block)"
          >
            {{ block.text }}
          </p>

          <ul
            v-else-if="block.kind === 'list'"
            class="selectable-block slide-list"
            :class="{ selected: selectedBlockId === block.id }"
            @click="selectBlock($event, block)"
          >
            <li v-for="item in block.items" :key="item">{{ item }}</li>
          </ul>

          <p
            v-else
            class="selectable-block slide-kicker"
            :class="[block.className, { selected: selectedBlockId === block.id }]"
            @click="selectBlock($event, block)"
          >
            {{ block.text }}
          </p>
        </template>
      </article>
    </div>

    <div v-else class="slidev-frame-wrap">
      <iframe v-if="previewUrl" class="slidev-frame" title="Slidev preview" :src="previewUrl" />
      <div v-else class="preview-empty">
        <p>Slidev dev serverはまだ起動していません。</p>
        <button type="button" :disabled="busy" @click="emit('startPreview')">
          Slidevプレビューを起動
        </button>
      </div>
    </div>
  </section>
</template>
