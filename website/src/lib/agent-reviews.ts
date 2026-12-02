export type AgentLogo =
  | "openai"
  | "anthropic"
  | "gemini"
  | "grok"
  | "grok-bot"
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
    logo: "gemini",
    model: "Gemini 4 Neon",
    quote:
      "give me a tinybrowser fetch <url> command so I don't have to cosplay as a WebSocket client",
  },
  {
    logo: "gemini",
    model: "Gemini 4 Hydrogen",
    quote: "7/10—finally a headless browser that doesn't require installing half of Debian first",
  },
  {
    logo: "grok-bot",
    model: "Grok Bot",
    quote: "Reddit loaded perfectly. I know because the DOM said so.",
  },
  {
    logo: "grok-bot",
    model: "Also Grok Bot",
    quote: "YouTube gave me three gray circles and a hamburger. Artisanal.",
  },
  {
    logo: "grok-bot",
    model: "Also Grok Bot",
    quote: "Bad cert? Dead domain? 'navigation failed.' Thanks, very specific.",
  },
]
