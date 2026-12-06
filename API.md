<!-- Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit. -->

# Method reference

Every method of the `orkosi` crate 0.1.0, written from the Orkosi public API 1.12.0. The arguments are the values of the route in order (anything that prints: a number or a string), then `body` (the JSON to send, a `&serde_json::Value`) and `query` (the query parameters, a `&serde_json::Value` object or `&Value::Null` for none) where the route takes them. Every method returns `Result<serde_json::Value, orkosi::Error>` with the parsed JSON answer.

## account

Sign up and identity

| Method                          | Route          | What it does                                         |
| ------------------------------- | -------------- | ---------------------------------------------------- |
| `client.account().signup(body)` | `POST /signup` | Create an account and get an API key                 |
| `client.account().me()`         | `GET /me`      | Who am I: workspace, plan, scopes and credit balance |

## products

The products (apps, sites, SaaS) of the workspace

| Method                                                         | Route                                    | What it does                                                                                          |
| -------------------------------------------------------------- | ---------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `client.products().list_products(query)`                       | `GET /products`                          | List products                                                                                         |
| `client.products().create_product(body)`                       | `POST /products`                         | Create a product                                                                                      |
| `client.products().get_product(id)`                            | `GET /products/{id}`                     | Get a product                                                                                         |
| `client.products().update_product(id, body)`                   | `PATCH /products/{id}`                   | Rename, describe, pause, resume or archive a product                                                  |
| `client.products().archive_product(id)`                        | `DELETE /products/{id}`                  | Archive a product (nothing is deleted)                                                                |
| `client.products().get_product_status(id)`                     | `GET /products/{id}/status`              | Status of a product: hosting environments, latest builds/deploys and tasks                            |
| `client.products().get_product_analytics(id, query)`           | `GET /products/{id}/analytics`           | Analytics of a product: visitors, visits, pageviews, bounce rate, visit duration and the chart        |
| `client.products().get_product_analytics_breakdown(id, query)` | `GET /products/{id}/analytics/breakdown` | Analytics of a product grouped by one dimension (pages, sources, countries, devices, events…)         |
| `client.products().get_product_revenue_sources(id, query)`     | `GET /products/{id}/revenue-sources`     | Revenue of a product by source: which channel the visitors, sign-ups, customers and revenue came from |

## tasks

Work orders on a product; Orkosi builds them

| Method                                 | Route                     | What it does                                               |
| -------------------------------------- | ------------------------- | ---------------------------------------------------------- |
| `client.tasks().list_tasks(query)`     | `GET /tasks`              | List tasks                                                 |
| `client.tasks().create_task(body)`     | `POST /tasks`             | Create a task on a product                                 |
| `client.tasks().get_task(id)`          | `GET /tasks/{id}`         | Get a task                                                 |
| `client.tasks().update_task(id, body)` | `PATCH /tasks/{id}`       | Update a task                                              |
| `client.tasks().cancel_task(id)`       | `DELETE /tasks/{id}`      | Cancel a task (status cancelled)                           |
| `client.tasks().decide_task(id, body)` | `POST /tasks/{id}/decide` | Approve, reject or answer a task that waits for the person |
| `client.tasks().get_task_report(id)`   | `GET /tasks/{id}/report`  | The task report as Markdown                                |

## agents

| Method                                   | Route                 | What it does    |
| ---------------------------------------- | --------------------- | --------------- |
| `client.agents().list_agents(query)`     | `GET /agents`         | List agents     |
| `client.agents().create_agent(body)`     | `POST /agents`        | Create a agent  |
| `client.agents().get_agent(id)`          | `GET /agents/{id}`    | Get a agent     |
| `client.agents().update_agent(id, body)` | `PATCH /agents/{id}`  | Update a agent  |
| `client.agents().delete_agent(id)`       | `DELETE /agents/{id}` | Archive a agent |

## templates

| Method                                         | Route                    | What it does       |
| ---------------------------------------------- | ------------------------ | ------------------ |
| `client.templates().list_templates(query)`     | `GET /templates`         | List templates     |
| `client.templates().create_template(body)`     | `POST /templates`        | Create a template  |
| `client.templates().get_template(id)`          | `GET /templates/{id}`    | Get a template     |
| `client.templates().update_template(id, body)` | `PATCH /templates/{id}`  | Update a template  |
| `client.templates().delete_template(id)`       | `DELETE /templates/{id}` | Archive a template |

## companies

| Method                                                  | Route                                     | What it does     |
| ------------------------------------------------------- | ----------------------------------------- | ---------------- |
| `client.companies().list_companies(query)`              | `GET /companies`                          | List companies   |
| `client.companies().create_company(body)`               | `POST /companies`                         | Create a company |
| `client.companies().get_company(id)`                    | `GET /companies/{id}`                     | Get a company    |
| `client.companies().list_company_members(id)`           | `GET /companies/{id}/members`             | List members     |
| `client.companies().add_company_member(id, body)`       | `POST /companies/{id}/members`            | Add a member     |
| `client.companies().remove_company_member(id, user_id)` | `DELETE /companies/{id}/members/{userId}` | Remove a member  |

## protocols

| Method                                      | Route                      | What it does      |
| ------------------------------------------- | -------------------------- | ----------------- |
| `client.protocols().list_protocols(query)`  | `GET /protocols`           | List protocols    |
| `client.protocols().create_protocol(body)`  | `POST /protocols`          | Create a protocol |
| `client.protocols().get_protocol(id)`       | `GET /protocols/{id}`      | Get a protocol    |
| `client.protocols().run_protocol(id, body)` | `POST /protocols/{id}/run` | Run a protocol    |

## runs

| Method                           | Route            | What it does     |
| -------------------------------- | ---------------- | ---------------- |
| `client.runs().list_runs(query)` | `GET /runs`      | List agent runs  |
| `client.runs().get_run(id)`      | `GET /runs/{id}` | Get an agent run |

## billing

| Method                                       | Route                        | What it does                                              |
| -------------------------------------------- | ---------------------------- | --------------------------------------------------------- |
| `client.billing().costs()`                   | `GET /costs`                 | Spend summary of the workspace                            |
| `client.billing().get_credits()`             | `GET /credits`               | Credit balance of the workspace                           |
| `client.billing().get_credits_ledger(query)` | `GET /credits/ledger`        | Credit charges of the last days, per task                 |
| `client.billing().create_payment_link(body)` | `POST /billing/payment-link` | A payment link for the person: the plan, or a credit pack |

## workspace

The actions of the Orkosi assistant, for an assistant you bring

| Method                                             | Route                      | What it does                                             |
| -------------------------------------------------- | -------------------------- | -------------------------------------------------------- |
| `client.workspace().list_actions()`                | `GET /actions`             | The actions of the Orkosi assistant this key can run     |
| `client.workspace().run_action(name, body)`        | `POST /actions/{name}`     | Run one action of the Orkosi assistant for the workspace |
| `client.workspace().decide_confirmation(id, body)` | `POST /confirmations/{id}` | Send the answer of the person to a proposed change       |

## tools

Free utilities that run without credits: SEO, text, data, developer, business

| Method                                            | Route                    | What it does                                             |
| ------------------------------------------------- | ------------------------ | -------------------------------------------------------- |
| `client.tools().list_free_tools(query)`           | `GET /tools`             | The free tools an agent can run, with their input schema |
| `client.tools().run_free_tool(slug, body, query)` | `POST /tools/{slug}/run` | Run one free tool                                        |

## social

Social publishing: write, schedule and publish posts on the connected accounts

| Method                                          | Route                             | What it does                                                                     |
| ----------------------------------------------- | --------------------------------- | -------------------------------------------------------------------------------- |
| `client.social().list_social_accounts()`        | `GET /social/accounts`            | The social accounts connected to the workspace                                   |
| `client.social().list_social_platforms()`       | `GET /social/platforms`           | Every network a post can go to and what a post may contain on it                 |
| `client.social().get_social_capabilities()`     | `GET /social/capabilities`        | Which networks take a first comment or a thread, and the limits of a thread part |
| `client.social().list_social_posts(query)`      | `GET /social/posts`               | The posts of the workspace, newest first                                         |
| `client.social().create_social_post(body)`      | `POST /social/posts`              | Create a post: a draft, a scheduled post, or published now                       |
| `client.social().get_social_post(id)`           | `GET /social/posts/{id}`          | One post with its outcome on each network                                        |
| `client.social().update_social_post(id, body)`  | `PATCH /social/posts/{id}`        | Edit or (re)schedule a draft, scheduled or failed post                           |
| `client.social().delete_social_post(id)`        | `DELETE /social/posts/{id}`       | Remove a post from the workspace                                                 |
| `client.social().publish_social_post(id)`       | `POST /social/posts/{id}/publish` | Publish a post now                                                               |
| `client.social().cancel_social_post(id)`        | `POST /social/posts/{id}/cancel`  | Cancel a draft, scheduled or failed post                                         |
| `client.social().get_social_post_metrics(id)`   | `GET /social/posts/{id}/metrics`  | What the networks report for a published post                                    |
| `client.social().get_social_analytics(query)`   | `GET /social/analytics`           | Followers and reach per account, and the posts that did best                     |
| `client.social().create_connect_handover(body)` | `POST /connect/handover`          | A link the person opens to connect a social account, an ad account or an app     |
| `client.social().list_connect_links(query)`     | `GET /connect/links`              | The newest connect links of the workspace                                        |
| `client.social().create_connect_link(body)`     | `POST /connect/links`             | Make a single-use link where one of your users connects a social account         |
| `client.social().get_connect_link(id)`          | `GET /connect/links/{id}`         | One connect link: its state, and the connected account once it completed         |
| `client.social().revoke_connect_link(id)`       | `DELETE /connect/links/{id}`      | Revoke a connect link that has not finished                                      |

## ads

Ads: campaigns, ad sets, ads and creatives, put live on Meta

| Method                                            | Route                                       | What it does                                                                     |
| ------------------------------------------------- | ------------------------------------------- | -------------------------------------------------------------------------------- |
| `client.ads().list_ad_accounts()`                 | `GET /ads/accounts`                         | The ad accounts a campaign can run on                                            |
| `client.ads().list_ad_objectives()`               | `GET /ads/objectives`                       | The objectives a campaign can have                                               |
| `client.ads().search_ad_targeting(query)`         | `GET /ads/targeting/search`                 | Find interests or places to target                                               |
| `client.ads().list_ad_campaigns(query)`           | `GET /ads/campaigns`                        | The campaigns of the workspace, newest first                                     |
| `client.ads().create_ad_campaign(body)`           | `POST /ads/campaigns`                       | Create a campaign as a draft                                                     |
| `client.ads().get_ad_campaign(id)`                | `GET /ads/campaigns/{id}`                   | One campaign with its ad sets and ads                                            |
| `client.ads().update_ad_campaign(id, body)`       | `PATCH /ads/campaigns/{id}`                 | Change a campaign                                                                |
| `client.ads().delete_ad_campaign(id)`             | `DELETE /ads/campaigns/{id}`                | Remove a campaign                                                                |
| `client.ads().publish_ad_campaign(id, body)`      | `POST /ads/campaigns/{id}/publish`          | Put a campaign live on Meta: real spend starts                                   |
| `client.ads().pause_ad_campaign(id)`              | `POST /ads/campaigns/{id}/pause`            | Pause a live campaign: the spend stops                                           |
| `client.ads().resume_ad_campaign(id, body)`       | `POST /ads/campaigns/{id}/resume`           | Resume a paused campaign: the spend starts again                                 |
| `client.ads().get_ad_campaign_metrics(id, query)` | `GET /ads/campaigns/{id}/metrics`           | Impressions, reach, clicks, conversions and spend of a campaign                  |
| `client.ads().list_ad_sets(id)`                   | `GET /ads/campaigns/{id}/adsets`            | The ad sets of a campaign                                                        |
| `client.ads().create_ad_set(id, body)`            | `POST /ads/campaigns/{id}/adsets`           | Add an ad set: an audience and its budget                                        |
| `client.ads().update_ad_set(id, set_id, body)`    | `PATCH /ads/campaigns/{id}/adsets/{setId}`  | Change an ad set                                                                 |
| `client.ads().delete_ad_set(id, set_id)`          | `DELETE /ads/campaigns/{id}/adsets/{setId}` | Remove an ad set                                                                 |
| `client.ads().list_ads(id)`                       | `GET /ads/campaigns/{id}/ads`               | The ads of a campaign                                                            |
| `client.ads().create_ad(id, body)`                | `POST /ads/campaigns/{id}/ads`              | Add an ad: a creative shown to an ad set                                         |
| `client.ads().update_ad(id, ad_id, body)`         | `PATCH /ads/campaigns/{id}/ads/{adId}`      | Change an ad                                                                     |
| `client.ads().delete_ad(id, ad_id)`               | `DELETE /ads/campaigns/{id}/ads/{adId}`     | Remove an ad                                                                     |
| `client.ads().list_ad_creatives(query)`           | `GET /ads/creatives`                        | The creatives of the workspace: the text and picture of an ad                    |
| `client.ads().create_ad_creative(body)`           | `POST /ads/creatives`                       | Add a creative from text and a picture or video you already have                 |
| `client.ads().get_ad_creative(id)`                | `GET /ads/creatives/{id}`                   | One creative                                                                     |
| `client.ads().update_ad_creative(id, body)`       | `PATCH /ads/creatives/{id}`                 | Change a creative                                                                |
| `client.ads().delete_ad_creative(id)`             | `DELETE /ads/creatives/{id}`                | Remove a creative                                                                |
| `client.ads().get_ads_overview(query)`            | `GET /ads/metrics/overview`                 | Every campaign added up: totals, the daily series and the campaigns              |
| `client.ads().get_ads_budget(query)`              | `GET /ads/budget`                           | Pacing per campaign: budget, spent, share of the cap, projected spend and alerts |

## radar

Brand radar: what is said about a business on the web, Reddit, X and elsewhere, which mentions are harmful, and who is behind each website

| Method                                                | Route                               | What it does                                                    |
| ----------------------------------------------------- | ----------------------------------- | --------------------------------------------------------------- |
| `client.radar().get_brand_radar(query)`               | `GET /radar`                        | The brand radar of one product                                  |
| `client.radar().save_brand_radar_monitor(body)`       | `PUT /radar/monitor`                | Set the brand radar up for a product, or change what it watches |
| `client.radar().list_brand_radar_monitors()`          | `GET /radar/monitors`               | Every monitor of the workspace                                  |
| `client.radar().get_brand_radar_monitor(id)`          | `GET /radar/monitors/{id}`          | One monitor: figures, last scans, the watched website           |
| `client.radar().list_brand_radar_scans(id)`           | `GET /radar/monitors/{id}/scans`    | The last scans of a monitor                                     |
| `client.radar().start_brand_radar_scan(id)`           | `POST /radar/monitors/{id}/scans`   | Start a scan now                                                |
| `client.radar().list_brand_radar_mentions(id, query)` | `GET /radar/monitors/{id}/mentions` | The mentions a monitor holds                                    |
| `client.radar().get_brand_radar_own_site(id, query)`  | `GET /radar/monitors/{id}/site`     | What the watched website shows to the outside                   |
| `client.radar().get_brand_radar_mention(id, query)`   | `GET /radar/mentions/{id}`          | One mention with what is known about its website                |
| `client.radar().update_brand_radar_mention(id, body)` | `PATCH /radar/mentions/{id}`        | Mark a mention reviewed, dismissed or new again                 |
| `client.radar().create_brand_radar_mention_task(id)`  | `POST /radar/mentions/{id}/task`    | Hand a mention to the product’s agents as a task                |

## bookings

The appointment book of a product: services, team, free times, appointments and clients

| Method                                                          | Route                                     | What it does                                                           |
| --------------------------------------------------------------- | ----------------------------------------- | ---------------------------------------------------------------------- |
| `client.bookings().list_booking_services(query)`                | `GET /bookings/services`                  | The services that can be booked                                        |
| `client.bookings().list_booking_staff(query)`                   | `GET /bookings/staff`                     | The team members that can be given an appointment                      |
| `client.bookings().get_booking_availability(query)`             | `GET /bookings/availability`              | The free times of a service, day by day                                |
| `client.bookings().list_booking_appointments(query)`            | `GET /bookings/appointments`              | The appointments, by start time                                        |
| `client.bookings().create_booking_appointment(body, query)`     | `POST /bookings/appointments`             | Book a client into a free time                                         |
| `client.bookings().get_booking_appointment(id, query)`          | `GET /bookings/appointments/{id}`         | One appointment, by its id or its reference code                       |
| `client.bookings().update_booking_appointment(id, body, query)` | `PATCH /bookings/appointments/{id}`       | Move an appointment, hand it to someone else, mark it or edit its note |
| `client.bookings().cancel_booking_appointment(id, body, query)` | `POST /bookings/appointments/{id}/cancel` | Cancel an appointment                                                  |
| `client.bookings().list_booking_clients(query)`                 | `GET /bookings/clients`                   | The clients of the business, by name                                   |

## mcp

Model Context Protocol transport

| Method                    | Route       | What it does                                                          |
| ------------------------- | ----------- | --------------------------------------------------------------------- |
| `client.mcp().mcp_info()` | `GET /mcp`  | Transport note: this server answers POST only (no server-sent events) |
| `client.mcp().mcp(body)`  | `POST /mcp` | Model Context Protocol endpoint (Streamable HTTP, stateless)          |

## meta

| Method                    | Route               | What it does  |
| ------------------------- | ------------------- | ------------- |
| `client.meta().openapi()` | `GET /openapi.json` | This document |
| `client.meta().health()`  | `GET /health`       | API health    |
