<p align="center"><img align="center" width="175" src="./art/levechat.png"></p>

<h1 align="center">LeveChat Server</h1>
<p align="center">Messaging that just works.</p>

---

> [!TIP]
> LeveChat is Licensed with the [AGPL-3.0 license](./LICENSE). **LeveChat Team** promises this software will forever remain Free and Open-Source.

> [!NOTE]
> If you want to follow the progress on LeveChat, you can go to our [Kaneo Board](https://task.zerohex.org/public-project/vfp8pmprukq8ye7hai6p8ad0) where you can see our roadmap

**LeveChat** is a _Free and Open-Source (FOSS)_ Instant Messaging platform that anyone can easily setup within minutes. LeveChat is designed to be _Fast, Secure, and Easy to Maintain_. LeveChat implements Decentralized Messaging for you to text others on different servers.

In the end, if you want an IM server that _just works_, is secure, fast, and lightweight - this might be a solid option for you.

## Why LeveChat?
If you're looking around for a self-hosted IM, you've likely noticed the toxic landscape that these servers are surrounded in. Matrix has government abuse ties and feels half-baked, XMPP doesn't support a lot of modern features like OIDC, Zulip is Open-Core, Mattermost is Open-Core, Rocket.Chat is Open-Core - **it all sucks**. Also, **why are they all focused on AI**?

LeveChat is designed to be used by people, to connect with people. This software is designed to be the breath of fresh air the FOSS community needs for IM.

## Requirements
LeveChat is built to be as minimal as possible in terms of dependencies, but there are _some_ requirements. If you're confused with _setup_ - Please, reference the [docker compose](./docker-compose.yaml) file

**PostgreSQL** - This was chosen over _sqlite_ due to it's fast and concurrent nature. Trust us, you'll thank us for not using _sqlite_ like the Matrix team.
