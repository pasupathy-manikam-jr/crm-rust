use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::ToSpan;

use crate::clock;
use crate::models::{Account, Activity, Contact, Contract, Deal, Lead, Note, Product, Stage, SupportCase, Team, User};

/// Seeded accounts, one per role: (name, email, password, role). With DEMO_LOGINS=true the login page also offers
/// them as one-click logins, so never enable that flag on a live server.
pub const LOGINS: [(&str, &str, &str, &str); 3] = [
    ("Admin", "admin@example.com", "Zx123456", "admin"),
    ("Sales manager", "manager@example.com", "Zx123456", "sales-manager"),
    ("Sales rep", "rep@example.com", "Zx123456", "sales-rep"),
];

/// The pipeline, in order: name, default probability (%), and kind (open, won, lost).
const STAGES: [(&str, u8, &str); 6] = [
    ("Qualification", 10, "open"),
    ("Needs analysis", 25, "open"),
    ("Proposal", 50, "open"),
    ("Negotiation", 75, "open"),
    ("Won", 100, "won"),
    ("Lost", 0, "lost"),
];

const PRODUCTS: [(&str, &str, i64, i64); 6] = [
    ("GPS tracker unit", "TRK-100", 450, 8),
    ("Fleet software licence (per vehicle / year)", "SW-FLEET", 360, 8),
    ("Installation (per site)", "SVC-INSTALL", 1200, 0),
    ("Temperature sensor", "SNS-TEMP", 185, 8),
    ("Annual support plan", "SVC-SUPPORT", 2400, 8),
    ("On-site training day", "SVC-TRAIN", 1800, 0),
];

/// Demo companies: (name, industry, city). Four per demo login.
const COMPANIES: [(&str, &str, &str); 12] = [
    ("Harbour Logistics Sdn Bhd", "Logistics", "Port Klang"),
    ("Cendana Foods", "Food & beverage", "Shah Alam"),
    ("Mutiara Cold Chain", "Logistics", "Penang"),
    ("Kinabalu Tours", "Travel", "Kota Kinabalu"),
    ("Selatan Builders", "Construction", "Johor Bahru"),
    ("Rimba Pharma", "Healthcare", "Petaling Jaya"),
    ("Delta Freight Lines", "Logistics", "Kuantan"),
    ("Sinar Retail Group", "Retail", "Kuala Lumpur"),
    ("Orkid Hospitality", "Hospitality", "Melaka"),
    ("Pantai Fisheries", "Agriculture", "Kuala Terengganu"),
    ("Tiga Bintang Couriers", "Logistics", "Ipoh"),
    ("Lembah Agro", "Agriculture", "Cameron Highlands"),
];

const PEOPLE: [(&str, &str, &str); 20] = [
    ("Aisyah", "Rahman", "Operations Manager"),
    ("Daniel", "Tan", "Fleet Manager"),
    ("Priya", "Nair", "Procurement Lead"),
    ("Hafiz", "Ismail", "IT Manager"),
    ("Mei Ling", "Wong", "Finance Director"),
    ("Arjun", "Kumar", "Logistics Coordinator"),
    ("Nurul", "Huda", "General Manager"),
    ("Jason", "Lim", "Head of Operations"),
    ("Siti", "Aminah", "Purchasing Officer"),
    ("Kevin", "Chong", "CEO"),
    ("Farah", "Aziz", "Business Analyst"),
    ("Ravi", "Shankar", "Warehouse Manager"),
    ("Grace", "Lee", "COO"),
    ("Imran", "Yusof", "Transport Supervisor"),
    ("Chloe", "Ng", "Marketing Manager"),
    ("Zul", "Hakim", "Owner"),
    ("Amelia", "Teo", "Office Manager"),
    ("Rashid", "Omar", "Safety Officer"),
    ("Vanessa", "Goh", "Project Manager"),
    ("Hui Min", "Chua", "Accountant"),
];

const LEAD_SOURCES: [&str; 5] = ["website", "referral", "event", "phone", "email"];
const LEAD_STATUSES: [&str; 4] = ["new", "contacted", "qualified", "lost"];
const ACTIVITY_TYPES: [&str; 4] = ["task", "call", "meeting", "email"];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let sales = Team::first_or_create(Team::name.eq("Sales"), create!(Team { .. })).await?;

    for (position, (name, probability, kind)) in STAGES.into_iter().enumerate() {
        let position = u16::try_from(position + 1).unwrap_or(u16::MAX);
        Stage::update_or_create(
            Stage::position.eq(position),
            create!(Stage {
                name,
                probability,
                kind,
                ..
            }),
        )
        .await?;
    }

    for (name, email, password, role) in LOGINS {
        let team_id = (role != "admin").then_some(sales.id);
        User::update_or_create(
            User::email.eq(email),
            create!(User {
                name,
                password,
                role: Some(role.to_owned()),
                team_id,
                email_verified_at: laravel::now(),
                ..
            }),
        )
        .await?;
    }

    demo_records().await?;
    demo_cases().await?;
    demo_contracts().await?;

    if !Product::query().exists().await? {
        for (name, sku, price, tax) in PRODUCTS {
            create!(Product {
                name,
                sku: Some(sku.to_owned()),
                unit_price: Decimal::from(price),
                tax_rate: Decimal::from(tax)
            })
            .await?;
        }
    }

    Ok(())
}

/// Sample accounts, contacts, deals, leads, activities and notes for each demo login, so every role has something
/// of its own to look at. Skipped once any account exists.
async fn demo_records() -> laravel::Result<()> {
    if Account::query().exists().await? {
        return Ok(());
    }
    let owners = demo_owners().await?;
    let stages = Stage::query().order_by(Stage::position.asc()).get().await?;
    let mut people = PEOPLE.iter().cycle();
    let mut n: usize = 0;

    for (index, owner) in owners.iter().enumerate() {
        let mut accounts = Vec::new();
        for (name, industry, city) in COMPANIES.iter().skip(index * 4).take(4) {
            n += 1;
            let slug: String = name
                .to_lowercase()
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .take(12)
                .collect();
            let account = create!(Account {
                name: *name,
                industry: Some(industry.to_string()),
                website: Some(format!("https://{slug}.example.com")),
                phone: Some(format!("+60 3-{:04} {:04}", 2000 + n * 37, 1000 + n * 53)),
                email: Some(format!("hello@{slug}.example.com")),
                billing_address: Some(format!("{} Jalan Perdana, {city}", 10 + n)),
                owner_id: owner.id,
            })
            .await?;

            let mut contacts = Vec::new();
            for _ in 0..2 {
                let (first, last, title) = people.next().copied().unwrap_or(("Alex", "Lee", "Manager"));
                contacts.push(
                    create!(Contact {
                        first_name: first,
                        last_name: last,
                        job_title: Some(title.to_owned()),
                        email: Some(format!(
                            "{}.{}@{slug}.example.com",
                            first.to_lowercase().replace(' ', ""),
                            last.to_lowercase()
                        )),
                        phone: Some(format!("+60 12-{:03} {:04}", 100 + n * 7, 2000 + n * 31)),
                        account_id: Some(account.id),
                        owner_id: owner.id,
                    })
                    .await?,
                );
            }

            for (offset, contact) in contacts.iter().enumerate() {
                let stage = &stages[(n + offset * 3) % stages.len()];
                create!(Deal {
                    name: format!(
                        "{} – {}",
                        account.name,
                        if offset == 0 {
                            "fleet rollout"
                        } else {
                            "support renewal"
                        }
                    ),
                    account_id: Some(account.id),
                    contact_id: Some(contact.id),
                    stage_id: stage.id,
                    amount: Decimal::from(
                        i64::try_from(5_000 + (n * 7_919 + offset * 3_571) % 95_000).unwrap_or(5_000)
                    ),
                    probability: stage.probability,
                    expected_close_date: clock::today()
                        .checked_add(i64::try_from((n * 11 + offset * 17) % 75).unwrap_or(0).days())
                        .ok(),
                    closed_at: stage.is_closed().then(|| laravel::now().timestamp()),
                    owner_id: owner.id,
                })
                .await?;
            }
            accounts.push(account);
        }

        for _ in 0..2 {
            let (first, last, title) = people.next().copied().unwrap_or(("Alex", "Lee", "Manager"));
            create!(Contact {
                first_name: first,
                last_name: last,
                job_title: Some(title.to_owned()),
                owner_id: owner.id
            })
            .await?;
        }

        let mut leads = Vec::new();
        for i in 0..5 {
            let (first, last, title) = people.next().copied().unwrap_or(("Alex", "Lee", "Manager"));
            leads.push(
                create!(Lead {
                    first_name: first,
                    last_name: last,
                    company: Some(format!("{last} Trading")),
                    job_title: Some(title.to_owned()),
                    email: Some(format!(
                        "{}@{}trading.example.com",
                        first.to_lowercase().replace(' ', ""),
                        last.to_lowercase()
                    )),
                    source: Some(LEAD_SOURCES[(index + i) % LEAD_SOURCES.len()].to_owned()),
                    status: LEAD_STATUSES[(index + i) % LEAD_STATUSES.len()],
                    owner_id: owner.id,
                })
                .await?,
            );
        }

        // A spread across overdue, today, upcoming, unscheduled and done, about this owner's records.
        let records: Vec<(&str, u64, String)> = accounts
            .iter()
            .map(|account| ("account", account.id, account.name.clone()))
            .chain(leads.iter().map(|lead| ("lead", lead.id, lead.full_name.clone())))
            .collect();
        for (i, days) in [Some(-3), Some(-1), Some(0), Some(0), Some(2), Some(5), None, Some(-6)]
            .into_iter()
            .enumerate()
        {
            let (kind, id, name) = &records[(i * 5 + index) % records.len()];
            let activity_type = ACTIVITY_TYPES[i % ACTIVITY_TYPES.len()];
            let due_at = days.and_then(|days: i64| {
                let date = clock::today().checked_add(days.days()).ok()?;
                let hour = i8::try_from(9 + i).unwrap_or(9);
                Some(clock::at(date.at(hour, 30, 0, 0)))
            });
            create!(Activity {
                kind: activity_type,
                subject: format!("{} {name}", subject_verb(activity_type)),
                due_at,
                done_at: (i == 7).then(|| laravel::now().timestamp() - 120.hours()),
                regarding_type: Some((*kind).to_owned()),
                regarding_id: Some(*id),
                owner_id: owner.id,
            })
            .await?;
        }

        for (kind, id, _) in records.iter().step_by(4).take(2) {
            create!(Note {
                notable_type: *kind,
                notable_id: *id,
                body: "Met at the trade fair; interested in tracking for the delivery fleet. Follow up after budget approval.",
                user_id: Some(owner.id),
            })
            .await?;
        }
    }

    Ok(())
}

/// A few cases per demo login: some within SLA, one past it, one resolved. Skipped once any case exists.
async fn demo_cases() -> laravel::Result<()> {
    if SupportCase::query().exists().await? {
        return Ok(());
    }
    let subjects = [
        "Tracker offline since this morning",
        "Wrong mileage on the monthly report",
        "Add two drivers to the fleet portal",
        "Invoice shows the old tax rate",
    ];
    for owner in demo_owners().await? {
        let accounts = Account::query()
            .filter(Account::owner_id.eq(owner.id))
            .order_by(Account::id.asc())
            .get()
            .await?;
        for (i, (priority, hours_ago)) in [("urgent", 1), ("high", 30), ("normal", 2), ("low", 50)]
            .into_iter()
            .enumerate()
        {
            let Some(account) = accounts.get(i % accounts.len().max(1)) else {
                break;
            };
            let mut case = create!(SupportCase {
                subject: subjects[i],
                description: Some("Reported by phone; the customer is waiting for an update.".to_owned()),
                priority,
                status: "open",
                account_id: Some(account.id),
                contact_id: first_contact(account).await?,
                created_at: laravel::now().timestamp() - (hours_ago as i64).hours(),
                owner_id: owner.id,
            })
            .await?;
            if i == 3 {
                update!(case { status: "resolved" }).await?;
            }
        }
    }
    Ok(())
}

/// Two contracts per demo login: one inside its renewal window, one later in the year. Skipped once any exists.
async fn demo_contracts() -> laravel::Result<()> {
    if Contract::query().exists().await? {
        return Ok(());
    }
    let names = [
        "Annual support",
        "Fleet tracking subscription",
        "Maintenance plan",
        "SaaS licence",
    ];
    let mut n: usize = 0;
    for owner in demo_owners().await? {
        let accounts = Account::query()
            .filter(Account::owner_id.eq(owner.id))
            .order_by(Account::id.asc())
            .get()
            .await?;
        for (i, days_left) in [20_i64, 150].into_iter().enumerate() {
            let Some(account) = accounts.get((i * 2 + 1) % accounts.len().max(1)) else {
                break;
            };
            n += 1;
            let end = clock::today().checked_add(days_left.days())?;
            let start = end.checked_sub(1.year())?;
            create!(Contract {
                name: format!("{} {}", names[n % names.len()], start.year()),
                account_id: account.id,
                contact_id: first_contact(account).await?,
                status: "active",
                start_date: start,
                end_date: end,
                value: Decimal::from(i64::try_from(2_000 + (n * 13_337) % 78_000).unwrap_or(2_000)),
                renewal_terms: Some("Renews yearly; 30 days written notice to cancel.".to_owned()),
                notice_days: 30_u16,
                owner_id: owner.id,
            })
            .await?;
        }
    }
    Ok(())
}

async fn demo_owners() -> laravel::Result<Vec<User>> {
    let emails: Vec<&str> = LOGINS.iter().map(|login| login.1).collect();
    User::query()
        .filter(User::email.is_in(emails))
        .order_by(User::id.asc())
        .get()
        .await
}

async fn first_contact(account: &Account) -> laravel::Result<Option<u64>> {
    Contact::query()
        .filter(Contact::account_id.eq(account.id))
        .order_by(Contact::id.asc())
        .value(Contact::id)
        .await
}

fn subject_verb(activity_type: &str) -> &'static str {
    match activity_type {
        "call" => "Call",
        "meeting" => "Meeting with",
        "email" => "Email",
        _ => "Follow up with",
    }
}
