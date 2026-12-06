// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

//! The areas of the API: one handle per area, reached from the [`Client`], one method per route.

use crate::Client;

mod account;
mod ads;
mod agents;
mod billing;
mod bookings;
mod companies;
mod mcp;
mod meta;
mod products;
mod protocols;
mod radar;
mod runs;
mod social;
mod tasks;
mod templates;
mod tools;
mod workspace;

pub use account::Account;
pub use ads::Ads;
pub use agents::Agents;
pub use billing::Billing;
pub use bookings::Bookings;
pub use companies::Companies;
pub use mcp::Mcp;
pub use meta::Meta;
pub use products::Products;
pub use protocols::Protocols;
pub use radar::Radar;
pub use runs::Runs;
pub use social::Social;
pub use tasks::Tasks;
pub use templates::Templates;
pub use tools::Tools;
pub use workspace::Workspace;

impl Client {
    /// Sign up and identity
    pub fn account(&self) -> Account<'_> {
        Account { client: self }
    }

    /// The products (apps, sites, SaaS) of the workspace
    pub fn products(&self) -> Products<'_> {
        Products { client: self }
    }

    /// Work orders on a product; Orkosi builds them
    pub fn tasks(&self) -> Tasks<'_> {
        Tasks { client: self }
    }

    /// The `agents` area of the API
    pub fn agents(&self) -> Agents<'_> {
        Agents { client: self }
    }

    /// The `templates` area of the API
    pub fn templates(&self) -> Templates<'_> {
        Templates { client: self }
    }

    /// The `companies` area of the API
    pub fn companies(&self) -> Companies<'_> {
        Companies { client: self }
    }

    /// The `protocols` area of the API
    pub fn protocols(&self) -> Protocols<'_> {
        Protocols { client: self }
    }

    /// The `runs` area of the API
    pub fn runs(&self) -> Runs<'_> {
        Runs { client: self }
    }

    /// The `billing` area of the API
    pub fn billing(&self) -> Billing<'_> {
        Billing { client: self }
    }

    /// The actions of the Orkosi assistant, for an assistant you bring
    pub fn workspace(&self) -> Workspace<'_> {
        Workspace { client: self }
    }

    /// Free utilities that run without credits: SEO, text, data, developer, business
    pub fn tools(&self) -> Tools<'_> {
        Tools { client: self }
    }

    /// Social publishing: write, schedule and publish posts on the connected accounts
    pub fn social(&self) -> Social<'_> {
        Social { client: self }
    }

    /// Ads: campaigns, ad sets, ads and creatives, put live on Meta
    pub fn ads(&self) -> Ads<'_> {
        Ads { client: self }
    }

    /// Brand radar: what is said about a business on the web, Reddit, X and elsewhere, which mentions are harmful, and who is behind each website
    pub fn radar(&self) -> Radar<'_> {
        Radar { client: self }
    }

    /// The appointment book of a product: services, team, free times, appointments and clients
    pub fn bookings(&self) -> Bookings<'_> {
        Bookings { client: self }
    }

    /// Model Context Protocol transport
    pub fn mcp(&self) -> Mcp<'_> {
        Mcp { client: self }
    }

    /// The `meta` area of the API
    pub fn meta(&self) -> Meta<'_> {
        Meta { client: self }
    }
}
