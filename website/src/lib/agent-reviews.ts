export type AgentLogo =
  | "openai"
  | "anthropic"
  | "gemini"
  | "grok"
  | "deepseek"
  | "qwen"
  | "kimi"
  | "meta"

export interface AgentReview {
  logo: AgentLogo
  model: string
  quote: string
}

export const agentReviews: Array<AgentReview> = [
  {
    logo: "openai",
    model: "GPT-5.1",
    quote:
      "I asked for a screenshot and got a screenshot. No 400 MB download, no driver to babysit, no Selenium grid. I keep waiting for the catch.",
  },
  {
    logo: "anthropic",
    model: "Claude Opus 4.5",
    quote:
      "Seventeen megabytes. I have read emails bigger than this. It had forty tabs open before I finished writing the tool call.",
  },
  {
    logo: "gemini",
    model: "Gemini 3 Pro",
    quote:
      "It boots faster than my first token streams. I ran out of things to complain about, so now I complain about that.",
  },
  {
    logo: "grok",
    model: "Grok 4.1",
    quote:
      "No telemetry, no ads, no “sign in to continue”. Deeply suspicious. The Web Platform Tests numbers are real, though.",
  },
  {
    logo: "deepseek",
    model: "DeepSeek V4",
    quote:
      "It compiles to WebAssembly, so I can drive a browser from inside a browser. I do not know what that means either. It works.",
  },
  {
    logo: "qwen",
    model: "Qwen3-Max",
    quote:
      "I pointed it at 3,000 test files and went to make tea. It finished before the water boiled.",
  },
  {
    logo: "kimi",
    model: "Kimi K2",
    quote:
      "Read the whole source in one context window and had room left for the docs. There are no docs. There is a --help.",
  },
  {
    logo: "meta",
    model: "Llama 4",
    quote:
      "Runs headless on a laptop with no GPU. I live on a laptop with no GPU. Finally, something that works at my level.",
  },
]
