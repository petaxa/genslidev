export interface AgentSettings {
  name: string;
  command: string;
}

export interface DesignTokens {
  mainColor: string;
  accentColor: string;
  backgroundColor: string;
  textColor: string;
  fontFamily: string;
  baseFontSize: string;
  headingFontSize: string;
  spacing: string;
  radius: string;
}

export interface ElementRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface ElementSource {
  path: string;
  line: number;
}

export interface ElementContext {
  slideNumber: number;
  tagName: string;
  id: string | null;
  className: string | null;
  innerText: string;
  outerHtml: string;
  rect: ElementRect;
  source: ElementSource | null;
}

export interface MessageContext {
  slideNumber: number | null;
  selectedElement: ElementContext | null;
  agentName: string | null;
  changedFiles: string[];
}

export interface ChatMessage {
  role: "user" | "assistant" | "system";
  content: string;
  timestamp: string;
  context: MessageContext | null;
}

export interface ProjectState {
  name: string;
  path: string;
  slidesMarkdown: string;
  designTokens: DesignTokens;
  chatHistory: ChatMessage[];
  agent: AgentSettings;
  previewUrl: string | null;
}

export interface CreateProjectRequest {
  projectName: string;
  baseDirectory: string;
  initialPrompt: string;
  agentName: string;
  agentCommand: string;
  template: string;
}

export interface SaveDesignTokensRequest {
  projectPath: string;
  designTokens: DesignTokens;
}

export interface RunAgentRequest {
  projectPath: string;
  instruction: string;
  agentName: string;
  agentCommand: string;
  slideNumber: number | null;
  selectedElement: ElementContext | null;
  designTokens: DesignTokens;
  chatHistory: ChatMessage[];
}

export interface AgentRunResult {
  ok: boolean;
  summary: string;
  stdout: string;
  stderr: string;
  exitCode: number | null;
  changedFiles: string[];
  project: ProjectState;
}

export interface PreviewResult {
  url: string;
  port: number;
  logPath: string;
}

export interface RecentProject {
  name: string;
  path: string;
  lastOpened: string;
}

export interface SlideBlockBase {
  id: string;
  line: number;
  text: string;
}

export interface HeadingBlock extends SlideBlockBase {
  kind: "heading";
  level: number;
}

export interface ParagraphBlock extends SlideBlockBase {
  kind: "paragraph";
}

export interface HtmlBlock extends SlideBlockBase {
  kind: "html";
  className: string | null;
}

export interface ListBlock {
  id: string;
  kind: "list";
  line: number;
  items: string[];
  text: string;
}

export type SlideBlock = HeadingBlock | ParagraphBlock | HtmlBlock | ListBlock;

export interface SlideSection {
  slideNumber: number;
  startLine: number;
  blocks: SlideBlock[];
}
