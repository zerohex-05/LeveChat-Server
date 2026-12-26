<p align="center"><img align="center" width="175" src="./art/levechat.png"></p>

<h1 align="center">LeveChat Server</h1>
<p align="center">Messaging that just works.</p>

---

> [!IMPORTANT]
> If you are visiting this repo from **GitHub**, please keep in mind the **real repository** is **not** located here.
> [Click Here](https://git.zerohex.org/LeveChat) to visit LeveChat Team's org on my Forgejo

**LeveChat** is a _Free and Open-Source (FOSS)_ Instant Messaging platform that anyone can easily setup within minutes. LeveChat is designed to be _Fast, Secure, and Easy to Maintain_.
LeveChat implements Decentralized Messaging for you to text others on different servers.

In the end, if you want an IM server that _just works_, is secure, fast, and lightweight - this might be a solid option for you.

## Why LeveChat?

**LeveChat** aims to solve a problem that I have seen in the space of Self-Hosted IM - complication, stability, and reliability. Levechat is not a protocol,
it is not a to-do-list, and it is not a business productivity suite. **LeveChat is a self-hosted instant messenger** first and foremost. Also, on that,
**LeveChat will always remain completely Free and Open-Source**, not _open-core_, as supported by using the AGPL-3.0 license.

I designed this to be as stable as possible while being cohearant enough to understand. Administrators/Maintainers have the complete choice of choosing what
features they want to use at any time! Everything is managed via the CLI utility and the Config File! Just run `levechat -h` to get a list of commands you can run!

If you want an instant messaging server, **LeveChat** might be a good pick. If you're curious on how progress is going, reference the above section with the link to my Kaneo board

## Project Board

If you want to follow the progress on LeveChat, you can go to our [Kaneo Board](https://task.zerohex.org/public-project/vfp8pmprukq8ye7hai6p8ad0) where you can see our roadmap

## AI Policy

AI is currently Not Allowed, except for one use case being debugging. For more information, read up on the [AI Policy](./AI_POLICY.md).

## Project Structure

This project is designed to be **completely modular**, so each function is broken up into it's own crate. Everything is eventually linked together into a single binary that contains
both the server, and management CLI.

Crate Name|Function
---|---
cli|The binary. It reads CLI arguments with `clap` and handles management and starting the server
core|Stores the LeveChat standard objects like **User**
server|Runs an `axum` webserver that is the heart of this project
storage|Handles interaction between the program and things like FS, PostgreSQL, and the reading the Config file.

## Requirements
LeveChat is built to be as minimal as possible in terms of dependencies, but there are _some_ requirements. If you're confused with _setup_ - Please, reference the [docker compose](./docker-compose.yaml) file

**PostgreSQL** - This was chosen over _sqlite_ due to it's fast and concurrent nature. Trust us, you'll thank us for not using _sqlite_ like the Matrix team.
