# Safe rendering

The template helpers build a URL, not a server-side request. Use the template engine's escaped echo when placing a URL in HTML. The URL contains a deterministic hash of the email address, not the address itself. Loading the image sends that hash to Gravatar. [Errors and privacy](exists.md#errors-and-privacy) explains what the existence check sends and logs.

The Blade component escapes its generated URL, alternative text and all forwarded attribute values. A value marked as HTML in Blade is still text in an image attribute. The component rejects names starting with `on` regardless of case, and reserves `src` and `srcset` so forwarded attributes can't replace the generated source. It doesn't validate the meaning of arbitrary custom attributes. Choose the attribute names in your template, and pass input as values to attributes intended to contain text.

See the [security policy](../SECURITY.md) for vulnerability reporting.
