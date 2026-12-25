Security

- Subscription and provider downloads no longer send a `Referer` header when they follow a redirect. It held the previous URL, including a token in its query when the redirect stayed on the same server.
