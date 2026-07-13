# CodeShare

Real-time collaborative code editor. Share a link, write code together.

## Stack

- **Backend** — Rust, Axum, WebSockets, in-memory cache
- **Frontend** — Askama templates, Ace Editor, Tailwind CSS

## Run

```bash
# Terminal 1 - backend (port 4000)
make backend

# Terminal 2 - frontend
make frontend
```

Then open the frontend URL, hit **Share** to copy a room link, and open it in another tab.

## How it works

- Each session gets a unique `room_id` in the URL
- Code changes are broadcast as Ace deltas over WebSocket to all clients in the room
- History is persisted in memory - restarting the server clears all sessions
