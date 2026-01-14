## Build tools & versions used

- Docker with Compose plugin `Docker version 29.0.2-rd, build 5a2d7eb`
- Cargo `cargo 1.92.0 (344c4567c 2025-10-21)`
- Zed editor `Zed 0.218.7 41bab92dac34777ae4256e5041f7b7236fd16cdd` with agent and inline disabled, my settings files below:
<details>
    <summary>Config Settings</summary>

```
$ cat ~/.config/zed/settings.json
// Zed settings
//
// For information on how to configure Zed, see the Zed
// documentation: https://zed.dev/docs/configuring-zed
//
// To see all of Zed's default settings without changing your
// custom settings, run `zed: open default settings` from the
// command palette (cmd-shift-p / ctrl-shift-p)
{
  "agent": {
    "always_allow_tool_actions": true,
    "default_profile": "ask",
    "default_model": {
      "provider": "copilot_chat",
      "model": "gpt-5",
    },
    //disables all agent AI
    "enabled": false,
    "model_parameters": [],
  },
  "features": {
    // no inline predictions
    "edit_prediction_provider": "none",
  },
  "ui_font_size": 16,
  "buffer_font_family": "B612 Mono",
  "buffer_font_size": 15,
  "theme": {
    "mode": "system",
    "light": "One Light",
    "dark": "One Dark",
  },

  "autosave": {
    "after_delay": {
      "milliseconds": 700,
    },
  },
  "languages": {
    "Elixir": {
      "language_servers": [
        "expert",
        "!elixir-ls",
        "!next-ls",
        "!lexical",
        "...",
      ],
    },
    "HEEX": {
      "language_servers": [
        "expert",
        "!elixir-ls",
        "!next-ls",
        "!lexical",
        "...",
      ],
    },
  },
}
```

</details>

- Developed in Ubuntu 25.10

```
$ cat /etc/os-release
PRETTY_NAME="Ubuntu 25.10"
NAME="Ubuntu"
VERSION_ID="25.10"
VERSION="25.10 (Questing Quokka)"
VERSION_CODENAME=questing
ID=ubuntu
ID_LIKE=debian
HOME_URL="https://www.ubuntu.com/"
SUPPORT_URL="https://help.ubuntu.com/"
BUG_REPORT_URL="https://bugs.launchpad.net/ubuntu/"
PRIVACY_POLICY_URL="https://www.ubuntu.com/legal/terms-and-policies/privacy-policy"
UBUNTU_CODENAME=questing
LOGO=ubuntu-logo
```

## Steps to run the app

Just use Docker with Compose at repository folder, if native:
```
docker compose up --build -d && docker compose logs -f app
```

if it's a plugin:
```
docker-compose up --build -d && docker-compose logs -f app
```

## What was the reason for your focus? What problems were you trying to solve?

This project focus on caching the lightning nodes ranking from a provider(mempool.space) and convert to the desired state following the business logic below:

- Should convert SATS to Bitcoin at the capacity field.
- Should provide a human-readable date format (rfc3339) from a unix timestamp.

## How long did you spend on this project?

About 2 days and a half working days.

## Did you make any trade-offs for this project? What would you have done differently with more time?

For a practical test used a lot of already proven crates by the community, kept as much as possible low LoC to facilitate the review.
Because of that I've relied heavily on serde macros which can cause error if the data changes at the provider. For example, changing the unix_timestamp to nano/micro seconds can move really in the future the first_seen field.

If I had more time I would add CI checks, Github Actions for example, also would add https://github.com/apalis-dev/apalis as the background job processor, and last but not least definitely would work in modularizing it.

## What do you think is the weakest part of your project?

Definitely could modularize more, I've kept in a single file to be easy for review.

## Is there any other information you’d like us to know?

I've never used Axum and sqlx, so it was good to learn more about it.
