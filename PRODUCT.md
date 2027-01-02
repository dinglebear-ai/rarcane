# Product

<!-- impeccable:product-schema 1 -->
<!-- Written from the README, the code and the Aurora design system, without an interview. The principles are inferred. Correct what is wrong. -->

## Platform

web

## Users

People who manage their Docker containers with Arcane and use an AI app such as Claude or Codex. Many have never set up an MCP server.

They come to:

- Ask which containers are stopped, or whether an image has an update.
- Restart or update something by asking.
- Look after Compose projects, volumes and networks.

## Product Purpose

rarcane lets an AI app manage Docker containers and Compose projects through Arcane. It works when a person can keep their containers healthy from a chat.

## Positioning

It works through Arcane, so Arcane's own rules about who may do what still count.

## Operating Context

- People meet it in 4 places: the README on GitHub and npm, the list of tools in their AI app, the answers in the chat, and the `rarcane` command.
- Most of its words are read inside another app, in a chat, beside tools of other servers. They have to make sense there on their own.
- With sign-in through Google turned on, people also see a few small sign-in pages. They come from Labby's shared sign-in library, so their look is changed there and not here.

## Capabilities and Constraints

- It needs a running Arcane, a web app for managing Docker, and an API key for it. rarcane does not replace Arcane and never talks to Docker itself.
- Stopping, restarting and deleting need a clear yes in each call. Other changes, such as starting a container, happen at once. Deleting a volume can lose data for good.
- Words: container, image, project, volume, network, environment, tool.

## Brand Commitments

- The name is rarcane, in small letters. Arcane is the separate project that it works with.
- The logo shows an open container with the app inside. Its colors are the same in every theme.
- The look and the wording follow Aurora, the design system of all Dinglebear projects.
- Plain English that someone who never ran a server understands. Whole sentences and sentence case. No emoji.

## Evidence on Hand

- `README.md` has real commands and settings, and `assets/` has the logo and the icons.
- There are no testimonials, user counts or benchmarks. Don't invent any.

## Product Principles

1. Say first what it does for the reader, then how to install it, then the details.
2. Say clearly what can be changed or lost before it happens.
3. A failure says what happened and what to do next.
4. Call things what Arcane calls them, so that people find them again there.

## Accessibility & Inclusion

- Plain English, short sentences, and one idea in each. A technical name gets a short explanation the first time.
- Every picture in the README has a text that says what it shows.
- Color or an icon never says something alone: there is always a word too.
