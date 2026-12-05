//! Quick start: the README shows this program, and CI builds and runs it.

use laravel_rust_gravatar::{Fallback, Gravatar, GravatarConfig, Size};

fn main() -> Result<(), laravel_rust_gravatar::Error> {
    // PHP's shipped settings: 80 pixels, .jpg, the mystery person, rating g.
    let gravatar = Gravatar::from_config(&GravatarConfig::from_env(&laravel::config::Env::default()));

    // PHP: Gravatar::get('someone@example.com')
    println!("{}", gravatar.url("someone@example.com")?);

    // PHP: Gravatar::fallback('retro')->get('someone@example.com', ['size' => 200])
    let url = gravatar
        .with()
        .size(Size::new(200)?)
        .fallback(Fallback::Retro)
        .url("Someone@Example.com")?;
    println!("{url}");

    // The next call is unaffected by the one before.
    println!("{}", gravatar.url("someone@example.com")?);

    // An invalid address is an error, never a URL. PHP throws InvalidEmailException.
    if let Err(error) = gravatar.url("not an email") {
        println!("{error}");
    }

    Ok(())
}
