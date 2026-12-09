//! My tasks (PHP `ActivityController`): the signed-in user's activities by default, `owner=everyone` for everyone
//! the user can see, `owner=<id>` for one person; plus logging, editing and deleting activities on any record.

pub mod calendar;
pub mod completion;
pub mod schedule;

use laravel::db::Condition;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};
use serde_json::{Map, json};

use crate::clock;
use crate::crm::list::{ListQuery, Listing, visible};
use crate::crm::options::{self, ACTIVITY_TYPES, choices, label};
use crate::crm::rules::{self, LocalDateTime};
use crate::crm::{self, activities};
use crate::i18n::tr;
use crate::models::{Activity, User};

/// Each tab narrows the activities and sets their order.
const TABS: [(&str, &str, &str); 5] = [
    ("overdue", "due_at", "asc"),
    ("today", "due_at", "asc"),
    ("upcoming", "due_at", "asc"),
    ("unscheduled", "created_at", "desc"),
    ("done", "done_at", "desc"),
];

#[laravel::input(fills = Activity)]
pub struct ActivityForm {
    #[serde(rename = "type")]
    #[validate(required, one_of("call", "meeting", "task", "email"))]
    pub kind: String,
    #[validate(required, max_length(255))]
    pub subject: String,
    #[validate(max_length(5000))]
    pub notes: Option<String>,
    #[fill(skip)]
    #[validate(LocalDateTime, label = "due date")]
    pub due_at: Option<String>,
    pub regarding_type: Option<String>,
    pub regarding_id: Option<u64>,
    #[validate(required, label = "assignee")]
    pub owner_id: u64,
}

impl ValidatesRequest for ActivityForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };
        if let Some(id) = request.route("activity") {
            let activity = match id.parse::<u64>() {
                Ok(id) => Activity::find(id).await?,
                Err(_) => None,
            };
            let visible = match activity {
                Some(activity) => activity.deleted_at.is_none() && user.can_see_owner(activity.owner_id).await?,
                None => false,
            };
            laravel::abort_unless(visible, 404)?;
        }
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = rules::user(request).await?;
        let rules = rules::reference(rules, "regarding_type", "regarding_id", &user);
        rules::owner(rules, &user).await
    }
}

impl ActivityForm {
    fn due_at(&self) -> Option<laravel::time::Timestamp> {
        self.due_at.as_deref().and_then(clock::parse_local)
    }
}

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request).with_default("owner", user.id.to_string());
    let (tab, sort, direction) = TABS
        .into_iter()
        .find(|(tab, ..)| *tab == query.get("tab"))
        .unwrap_or(TABS[1]);
    let listing = Listing {
        kind: None,
        searchable: &["subject"],
        sortable: &[],
        default_sort: sort,
        default_direction: direction,
    };

    let builder = visible(Activity::query(), &user)
        .await?
        .with(Activity::owner)
        .filter(in_tab(tab));
    let (page, mut filters) = listing.paginate(&query, builder).await?;
    let mut items = Vec::new();
    let page = page.map(|activity| items.push(activity));
    let mut presented = activities::present(items).await?.into_iter();
    let page = page.map(|()| presented.next().unwrap_or_default());

    let owner = query.get("owner");
    let mut counts = Map::new();
    for (name, ..) in TABS {
        let count = visible(Activity::query(), &user)
            .await?
            .filter(in_tab(name))
            .when_some(query.owner_id(), |builder, owner| {
                builder.filter(Activity::owner_id.eq(owner))
            })
            .count()
            .await?;
        counts.insert(name.to_owned(), json!(count));
    }
    filters.insert("tab".to_owned(), json!(tab));
    filters.insert("owner".to_owned(), json!(own_or(owner, &user)));

    Ok(inertia::render(
        "activities/index",
        props! {
            activities => page,
            filters => filters,
            counts => counts,
            owners => options::owners(&user).await?,
            types => choices(&ACTIVITY_TYPES),
        },
    ))
}

pub async fn store(Valid(input): Valid<ActivityForm>) -> laravel::Result<Redirect> {
    let activity = create!(Activity {
        due_at: input.due_at(),
        ..&input
    })
    .await?;
    crm::toast("success", tr(":type logged.", &[("type", &label(&activity.kind))]))?;

    Ok(Redirect::back())
}

pub async fn update(mut activity: Activity, Valid(input): Valid<ActivityForm>) -> laravel::Result<Redirect> {
    update!(activity {
        due_at: input.due_at(),
        ..&input
    })
    .await?;
    crm::toast("success", tr(":subject updated.", &[("subject", &activity.subject)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut activity: Activity) -> laravel::Result<Redirect> {
    crm::ensure_visible(&user, activity.owner_id, activity.deleted_at).await?;
    update!(activity {
        deleted_at: laravel::now()
    })
    .await?;
    crm::toast("success", tr(":subject deleted.", &[("subject", &activity.subject)]))?;

    Ok(Redirect::back())
}

/// Today runs in the business time zone.
fn in_tab(tab: &str) -> Condition {
    let today = clock::start_of(clock::today());
    let tomorrow = clock::start_of(clock::today().tomorrow().unwrap_or(clock::today()));
    let open = Activity::done_at.is_null();
    match tab {
        "overdue" => Activity::overdue(),
        "today" => open & Activity::due_at.ge(today) & Activity::due_at.lt(tomorrow),
        "upcoming" => open & Activity::due_at.ge(tomorrow),
        "unscheduled" => open & Activity::due_at.is_null(),
        _ => !Activity::done_at.is_null(),
    }
}

/// The owner filter as the page shows it: blank when it's the user's own activities.
fn own_or<'a>(owner: &'a str, user: &User) -> &'a str {
    if owner == user.id.to_string() { "" } else { owner }
}
