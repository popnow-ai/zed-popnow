# PopNow MCP Server — Setup

Connect Zed's agent panel to [PopNow](https://popnow.ai) to discover models, check exact USD price quotes, and generate AI images, videos, music, and speech directly from your editor.

All requests are metered directly in USD from your PopNow API balance, and failed tasks are automatically refunded.

## 1. Create a PopNow API key

Create an API key (with an optional spend cap) at:

**<https://popnow.ai/api/console/keys>**

Your key begins with `sk-popnow-`.

## 2. Configure Zed settings

Open `zed: open settings` and add:

```json
{
  "context_servers": {
    "popnow": {
      "settings": {
        "popnow_api_key": "sk-popnow-your-key-here"
      }
    }
  }
}
```

Optional: set `"popnow_mcp_url"` inside `"settings"` if you need to override the default endpoint (`https://api.popnow.ai/api/v1/mcp`).

## Requirements

- **Node.js** 18 or newer.

This extension automatically installs and keeps the [`@popnow/mcp`](https://www.npmjs.com/package/@popnow/mcp) stdio bridge up to date using Zed's Node runtime.

## Links

- PopNow API docs: <https://popnow.ai/api/docs>
- PopNow MCP docs: <https://popnow.ai/api/mcp>
- npm package: <https://www.npmjs.com/package/@popnow/mcp>
