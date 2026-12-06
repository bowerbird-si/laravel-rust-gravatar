//! Exercise the Blade helper and component directly and through Laravel.

#![cfg(feature = "oxblade")]
#![allow(clippy::unwrap_used, reason = "test setup fails on invalid input")]

use laravel::{Application, view::view};
use laravel_rust_gravatar::{GravatarConfig, GravatarServiceProvider, Groups, Overrides, Size, blade, core};
use oxblade::{
    engine::Environment,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

const EMAIL: &str = "someone@example.com";
const IMAGE: &str =
    "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg";

fn environment() -> Environment<MemoryLoader> {
    let mut groups = Groups::new();
    groups
        .insert("thumbnail", Overrides::new().size(Size::new(48).unwrap()))
        .unwrap();
    blade::register(
        Environment::builder(MemoryLoader::new()),
        core::Gravatar::default().groups(groups),
    )
    .build()
}

#[test]
fn helper_returns_a_plain_url_for_the_default_and_named_group() {
    let env = environment();
    let data = ValueMap::from([("email".into(), Value::string(EMAIL))]);
    assert_eq!(
        env.render_str(
            "{{ gravatar(email) }}|{{ gravatar(email, 'thumbnail') }}",
            data.clone(),
        )
        .unwrap(),
        format!("{IMAGE}?s=80&amp;d=mp&amp;r=g|{IMAGE}?s=48&amp;d=mp&amp;r=g")
    );
    let error = env.render_str("{!! gravatar(email) !!}", data).unwrap_err();
    assert!(
        error.to_string().contains("raw echo requires trusted HTML"),
        "{error}"
    );
}

#[test]
fn component_renders_a_decorative_avatar_by_default() {
    let html = environment()
        .render_str(
            r#"<x-gravatar email="someone@example.com" />"#,
            Default::default(),
        )
        .unwrap();
    assert_eq!(
        html,
        format!(r#"<img src="{IMAGE}?s=80&amp;d=mp&amp;r=g" alt="">"#)
    );
}

#[test]
fn component_applies_the_group_then_prop_overrides_and_forwards_attributes() {
    let env = environment();
    let html = env
        .render_str(
            r#"<x-gravatar :email="email" group="thumbnail" default="retro" rating="pg" alt="Profile photo" class="avatar" data-user="42" loading="lazy" />"#,
            ValueMap::from([("email".into(), Value::string(EMAIL))]),
        )
        .unwrap();
    assert!(
        html.starts_with(&format!(
            r#"<img src="{IMAGE}?s=48&amp;d=retro&amp;r=pg" alt="Profile photo""#
        )),
        "{html}"
    );
    for attr in [r#"class="avatar""#, r#"data-user="42""#, r#"loading="lazy""#] {
        assert!(html.contains(attr), "{html}");
    }

    for size in [r#"size="64""#, r#":size="64""#] {
        let template = format!(r#"<x-gravatar email="{EMAIL}" group="thumbnail" {size} />"#);
        assert_eq!(
            env.render_str(&template, Default::default()).unwrap(),
            format!(r#"<img src="{IMAGE}?s=64&amp;d=mp&amp;r=g" alt="">"#)
        );
    }
    assert!(
        env.render_str(r#"{{ gravatar('someone@example.com') }}"#, Default::default())
            .unwrap()
            .contains("?s=80&amp;")
    );
}

#[test]
fn invalid_arguments_fail_with_a_render_error() {
    let env = environment();
    for (template, message) in [
        (r#"<x-gravatar />"#, "email"),
        (
            r#"<x-gravatar email="someone@example.com" group="missing" />"#,
            "no Gravatar configuration group",
        ),
        (
            r#"{{ gravatar('someone@example.com', 'missing') }}"#,
            "no Gravatar configuration group",
        ),
        (r#"{{ gravatar() }}"#, "email"),
        (r#"{{ gravatar('someone@example.com', 42) }}"#, "group"),
        (
            r#"<x-gravatar email="someone@example.com" size="0" />"#,
            "the size must be between 1 and 2048 pixels",
        ),
        (
            r#"<x-gravatar email="someone@example.com" rating="bad" />"#,
            "the maximum rating",
        ),
        (
            r#"<x-gravatar email="someone@example.com" default="javascript:alert(1)" />"#,
            "the fallback",
        ),
        (
            r#"<x-gravatar :email="email" />"#,
            "Please specify a valid email address",
        ),
    ] {
        let data = ValueMap::from([("email".into(), Value::string("Jane <not-an-address>"))]);
        let error = env.render_str(template, data).unwrap_err().to_string();
        assert!(error.contains(message), "{template}: {error}");
        assert!(!error.contains("not-an-address"), "{template}: {error}");
    }
}

#[test]
fn component_escapes_bound_text_and_html_as_attribute_values() {
    let env = environment();
    let payload = r#"" onerror="alert(1)" ><svg /> & '"#;
    let escaped = "&quot; onerror=&quot;alert(1)&quot; &gt;&lt;svg /&gt; &amp; &#039;";
    for label in [Value::string(payload), Value::html(payload)] {
        let html = env
            .render_str(
                r#"<x-gravatar email="someone@example.com" :alt="label" :data-label="label" />"#,
                ValueMap::from([("label".into(), label)]),
            )
            .unwrap();
        assert_eq!(
            html,
            format!(r#"<img src="{IMAGE}?s=80&amp;d=mp&amp;r=g" alt="{escaped}" data-label="{escaped}">"#)
        );
    }
}

#[test]
fn component_does_not_double_encode_echoes_in_forwarded_attributes() {
    let html = environment()
        .render_str(
            r#"<x-gravatar email="someone@example.com" title="{{ label }}" :aria-label="e(label)" />"#,
            ValueMap::from([("label".into(), Value::string("Jane & Joe"))]),
        )
        .unwrap();
    assert!(html.contains(r#"title="Jane &amp; Joe""#), "{html}");
    assert!(html.contains(r#"aria-label="Jane &amp; Joe""#), "{html}");
}

#[test]
fn component_rejects_event_handlers_and_image_source_overrides() {
    let env = environment();
    for attribute in ["onerror", "OnLoAd", "src", "SRCSET"] {
        let template = format!(r#"<x-gravatar email="{EMAIL}" {attribute}="anything" />"#);
        let error = env
            .render_str(&template, Default::default())
            .unwrap_err()
            .to_string();
        assert!(error.contains("not allowed"), "{template}: {error}");
    }
}

#[tokio::test]
async fn provider_registers_both_blade_extensions_with_the_apps_final_config() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(GravatarServiceProvider);
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        })
        .with_config(|config, _| {
            let config = config.section_mut::<GravatarConfig>();
            config.size = Some(Size::new(96).unwrap());
            config
                .group("thumbnail", Overrides::new().size(Size::new(48).unwrap()))
                .unwrap();
        })
        .with_views(|views, _| {
            views.namespace("gravatar-test", laravel::embed!("tests/views"));
        })
        .create();
    app.boot().await.unwrap();
    let html = app
        .scope(async || {
            view("gravatar-test::avatar-blade", ())
                .render()
                .unwrap()
                .into_string()
        })
        .await;
    assert_eq!(
        html.trim_end(),
        format!("{IMAGE}?s=96&amp;d=mp&amp;r=g\n<img src=\"{IMAGE}?s=48&amp;d=mp&amp;r=g\" alt=\"\">")
    );
}
