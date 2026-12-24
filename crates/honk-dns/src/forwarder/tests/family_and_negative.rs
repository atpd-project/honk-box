use super::*;
use crate::outcome::{OutcomeStatus, Provenance, ResponseClass};
/// Mock upstream answering per query qtype.
struct QtypeMock {
    a: Result<Vec<u8>, honk_outbound::SharedError>,
    aaaa: Result<Vec<u8>, honk_outbound::SharedError>,
    call_count: AtomicUsize,
}

#[async_trait]
impl DnsUpstreamPool for QtypeMock {
    async fn query(&self, _upstream_name: &str, raw_query: &[u8]) -> anyhow::Result<Vec<u8>> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        let (_, qtype) = parse_dns_question(raw_query).expect("question");
        match qtype {
            1 => self.a.clone(),
            28 => self.aaaa.clone(),
            _ => {
                let context = crate::query::QueryContext::parse(raw_query).expect("query context");
                Ok(make_empty_response(raw_query, &context))
            }
        }
        .map_err(anyhow::Error::new)
    }
}

fn qtype_mock(a: Vec<u8>, aaaa: Vec<u8>) -> Arc<QtypeMock> {
    Arc::new(QtypeMock {
        a: Ok(a),
        aaaa: Ok(aaaa),
        call_count: AtomicUsize::new(0),
    })
}

#[tokio::test]
async fn test_only_strategy_filters_at_request_time() {
    let mock = qtype_mock(
        make_a_response([10, 0, 0, 1], 300),
        make_aaaa_response(TEST_V6, 300),
    );
    let forwarder = DnsForwarder::new(
        Arc::clone(&mock) as Arc<dyn DnsUpstreamPool>,
        test_cache(),
        test_router(),
    )
    .with_strategy(DnsStrategy::Ipv4Only);

    let resp = forwarder
        .resolve(&build_dns_query("example.com", 28))
        .await
        .unwrap();
    assert_eq!(answer_count(&resp), 0, "AAAA must be answered NODATA");
    assert_eq!(
        mock.call_count.load(Ordering::SeqCst),
        0,
        "filtered query must never reach upstream"
    );
}

/// A cached NXDOMAIN must be answered as NXDOMAIN (rcode 3), never
/// upgraded to SERVFAIL — the two have opposite client semantics.
#[tokio::test]
async fn prefer_strategies_leave_client_answers_alone() {
    for strategy in [DnsStrategy::PreferIpv4, DnsStrategy::PreferIpv6] {
        let mock = qtype_mock(
            make_a_response([10, 0, 0, 1], 300),
            make_aaaa_response(TEST_V6, 300),
        );
        let forwarder = DnsForwarder::new(Arc::clone(&mock) as _, test_cache(), test_router())
            .with_strategy(strategy);
        // The second round answers from the cache.
        for _ in 0..2 {
            for qtype in [1, 28] {
                let response = forwarder
                    .resolve(&build_dns_query("example.com", qtype))
                    .await
                    .unwrap();
                assert_eq!(answer_count(&response), 1, "{strategy:?} type {qtype}");
            }
        }
        assert_eq!(mock.call_count.load(Ordering::SeqCst), 2);
    }
}

#[tokio::test]
async fn ipv4_only_hides_ipv6_hints_of_https_answers_and_their_cache() {
    struct HttpsUpstream(AtomicUsize);

    #[async_trait]
    impl DnsUpstreamPool for HttpsUpstream {
        async fn query(&self, _: &str, raw_query: &[u8]) -> anyhow::Result<Vec<u8>> {
            self.0.fetch_add(1, Ordering::SeqCst);
            let mut response = raw_query.to_vec();
            response[2..4].copy_from_slice(&[0x81, 0x80]);
            response[7] = 1;
            response
                .extend_from_slice(b"\xc0\x0c\0\x41\0\x01\0\0\x01\x2c\0\x17\0\x01\0\0\x06\0\x10");
            response.extend_from_slice(&TEST_V6);
            Ok(response)
        }
    }

    let upstream = Arc::new(HttpsUpstream(AtomicUsize::new(0)));
    let forwarder = DnsForwarder::new(Arc::clone(&upstream) as _, test_cache(), test_router())
        .with_strategy(DnsStrategy::Ipv4Only);
    for _ in 0..2 {
        let response = forwarder
            .resolve(&build_dns_query("example.com", 65))
            .await
            .unwrap();
        assert_eq!(answer_count(&response), 1);
        assert!(!response.windows(16).any(|bytes| bytes == TEST_V6));
    }
    assert_eq!(upstream.0.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_negative_cache_returns_nxdomain_not_servfail() {
    let query = make_a_query();
    let nx = make_nxdomain_response(&query, 30, 20);
    let mock = Arc::new(MockUpstream::new(nx));
    let cache = test_cache();
    let forwarder = DnsForwarder::new(Arc::clone(&mock) as _, cache, test_router());

    let resp = forwarder.resolve(&query).await.expect("first nxdomain");
    assert_eq!(resp[3] & 0x0f, 3);
    assert_eq!(mock.call_count.load(Ordering::SeqCst), 1);

    let resp2 = forwarder.resolve(&query).await.expect("cached nxdomain");
    assert_eq!(resp2[3] & 0x0f, 3, "cached negative must stay NXDOMAIN");
    assert_eq!(resp2[0..2], query[0..2], "txid must match the query");
    assert_eq!(
        mock.call_count.load(Ordering::SeqCst),
        1,
        "negative hit must not re-query upstream"
    );
}

#[tokio::test]
async fn nxdomain_with_fixed_zero_ttl_is_not_cached() {
    let query = make_a_query();
    let response = make_nxdomain_response(&query, 30, 20);
    let mock = Arc::new(MockUpstream::new(response));
    let fixed_ttl = std::collections::HashMap::from([("example.com".to_owned(), 0)]);
    let router = Arc::new(
        DnsRouter::new_with_fixed_ttl(&DnsRouting::default(), &fixed_ttl).expect("router"),
    );
    let forwarder =
        DnsForwarder::new(Arc::clone(&mock) as _, test_cache(), router).with_cache_ttl(600);

    for _ in 0..2 {
        let outcome = forwarder.resolve_outcome(&query).await.unwrap();
        assert!(!outcome.expiry().is_cacheable());
    }
    assert_eq!(mock.call_count.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn nxdomain_without_soa_or_zero_soa_ttl_is_not_cached() {
    let query = make_a_query();
    for response in [
        make_nxdomain_without_soa_response(&query),
        make_nxdomain_response(&query, 0, 20),
    ] {
        let mock = Arc::new(MockUpstream::new(response));
        let forwarder = DnsForwarder::new(Arc::clone(&mock) as _, test_cache(), test_router())
            .with_cache_ttl(600);

        for _ in 0..2 {
            let outcome = forwarder.resolve_outcome(&query).await.unwrap();
            assert!(!outcome.expiry().is_cacheable());
        }
        assert_eq!(mock.call_count.load(Ordering::SeqCst), 2);
    }
}

#[tokio::test]
async fn cache_disabled_nxdomain_preserves_shared_positive() {
    let query = make_a_query();
    let cache = test_cache();
    let positive = Arc::new(MockUpstream::new(make_a_response([192, 0, 2, 1], 600)));
    let negative = Arc::new(MockUpstream::new(make_nxdomain_without_soa_response(
        &query,
    )));
    let cached = DnsForwarder::new(
        Arc::clone(&positive) as _,
        Arc::clone(&cache),
        test_router(),
    );
    let uncached = DnsForwarder::new(negative, cache, test_router()).with_cache_enabled(false);

    let initial = cached.resolve_outcome(&query).await.unwrap();
    let outcome = uncached.resolve_outcome(&query).await.unwrap();
    assert_eq!(outcome.response_class(), ResponseClass::Nxdomain);
    let retained = cached.resolve_outcome(&query).await.unwrap();
    assert_eq!(retained.provenance(), Provenance::Cache);
    assert_eq!(retained.answer_ips(), initial.answer_ips());
    assert_eq!(positive.call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn cache_disabled_zero_ttl_positive_preserves_shared_positive() {
    let query = make_a_query();
    let cache = test_cache();
    let positive = Arc::new(MockUpstream::new(make_a_response([192, 0, 2, 1], 600)));
    let replacement = Arc::new(MockUpstream::new(make_a_response([192, 0, 2, 2], 0)));
    let cached = DnsForwarder::new(
        Arc::clone(&positive) as _,
        Arc::clone(&cache),
        test_router(),
    );
    let uncached = DnsForwarder::new(replacement, cache, test_router()).with_cache_enabled(false);

    let initial = cached.resolve_outcome(&query).await.expect("initial");
    let outcome = uncached
        .resolve_outcome(&query)
        .await
        .expect("zero-TTL positive");
    assert!(!outcome.expiry().is_cacheable());
    let retained = cached
        .resolve_outcome(&query)
        .await
        .expect("retained positive");
    assert_eq!(retained.provenance(), Provenance::Cache);
    assert_eq!(retained.answer_ips(), initial.answer_ips());
    assert_eq!(positive.call_count.load(Ordering::SeqCst), 1);
}

/// A cached SERVFAIL stays SERVFAIL (rcode 2) on later hits.
#[tokio::test]
async fn test_negative_cache_keeps_servfail_rcode() {
    let mut sf = make_a_response([93, 184, 216, 34], 1);
    sf[3] = 0x82; // QR + RA + SERVFAIL
    let mock = Arc::new(MockUpstream::new(sf));
    let cache = test_cache();
    let forwarder = DnsForwarder::new(Arc::clone(&mock) as _, cache, test_router());
    let query = make_a_query();

    let _ = forwarder.resolve(&query).await;
    // Second hit: still rcode 2, no extra upstream call.
    let resp2 = forwarder.resolve(&query).await.expect("cached servfail");
    assert_eq!(resp2[3] & 0x0f, 2);
    assert_eq!(mock.call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn nodata_soa_lifetime_uses_minimum_and_cap_not_optimistic_ttl() {
    let query = make_a_query();
    for (ttl, minimum, expected) in [(30, 20, 20), (600, 600, 300)] {
        let response = nodata_response("example.com", 1, Some((ttl, minimum)));
        let upstream = Arc::new(MockUpstream::new(response));
        let forwarder = DnsForwarder::new(Arc::clone(&upstream) as _, test_cache(), test_router())
            .with_cache_ttl(600);
        let first = forwarder.resolve_outcome(&query).await.unwrap();
        assert_eq!(first.expiry().ttl(), Duration::from_secs(expected));
        let cached = forwarder.resolve_outcome(&query).await.unwrap();
        assert_eq!(cached.provenance(), Provenance::Cache);
        assert_eq!(upstream.call_count.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn nodata_without_soa_or_zero_soa_ttl_is_not_cached() {
    let query = make_a_query();
    for soa in [None, Some((0, 20))] {
        let upstream = Arc::new(MockUpstream::new(nodata_response("example.com", 1, soa)));
        let forwarder = DnsForwarder::new(Arc::clone(&upstream) as _, test_cache(), test_router())
            .with_cache_ttl(600);
        for _ in 0..2 {
            let outcome = forwarder.resolve_outcome(&query).await.unwrap();
            assert!(!outcome.expiry().is_cacheable());
        }
        assert_eq!(upstream.call_count.load(Ordering::SeqCst), 2);
    }
}

#[tokio::test]
async fn nodata_fixed_ttl_overrides_missing_soa_and_negative_cap() {
    let query = make_a_query();
    let upstream = Arc::new(MockUpstream::new(nodata_response("example.com", 1, None)));
    let fixed_ttl = std::collections::HashMap::from([("example.com".to_owned(), 3600)]);
    let router = Arc::new(
        DnsRouter::new_with_fixed_ttl(&DnsRouting::default(), &fixed_ttl).expect("router"),
    );
    let forwarder =
        DnsForwarder::new(Arc::clone(&upstream) as _, test_cache(), router).with_cache_ttl(600);
    let first = forwarder.resolve_outcome(&query).await.unwrap();
    assert_eq!(first.expiry().ttl(), Duration::from_secs(3600));
    let cached = forwarder.resolve_outcome(&query).await.unwrap();
    assert_eq!(cached.provenance(), Provenance::Cache);
    assert_eq!(upstream.call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn nodata_response_policy_reject_caches_synthetic_for_rejected_soa_lifetime() {
    use honk_config::dns::{DnsResponseAction, DnsResponseRouting};

    let query = make_a_query();
    let routing = DnsRouting {
        response: DnsResponseRouting {
            rules: Vec::new(),
            fallback: DnsResponseAction::Reject,
        },
        ..Default::default()
    };
    let upstream = Arc::new(MockUpstream::new(nodata_response(
        "example.com",
        1,
        Some((30, 20)),
    )));
    let forwarder = DnsForwarder::new(
        Arc::clone(&upstream) as _,
        test_cache(),
        Arc::new(DnsRouter::new(&routing).expect("router")),
    )
    .with_cache_ttl(600);
    let first = forwarder.resolve_outcome(&query).await.unwrap();
    assert_eq!(first.status(), OutcomeStatus::Rejected);
    assert_eq!(first.expiry().ttl(), Duration::from_secs(20));
    assert_eq!(first.reusable().len(), query.len());
    assert_eq!(first.reusable()[3] & 0x0f, 0);
    let cached = forwarder.resolve_outcome(&query).await.unwrap();
    assert_eq!(cached.provenance(), Provenance::Cache);
    assert_eq!(cached.reusable(), first.reusable());
    assert_eq!(upstream.call_count.load(Ordering::SeqCst), 1);

    let positive = Arc::new(MockUpstream::new(make_a_response([192, 0, 2, 1], 30)));
    let positive_router = Arc::new(DnsRouter::new(&routing).unwrap());
    let positive_forwarder =
        DnsForwarder::new(Arc::clone(&positive) as _, test_cache(), positive_router)
            .with_cache_ttl(600);
    let rejected = positive_forwarder.resolve_outcome(&query).await.unwrap();
    assert_eq!(rejected.status(), OutcomeStatus::Rejected);
    assert_eq!(rejected.expiry().ttl(), Duration::from_secs(600));
    let cached = positive_forwarder.resolve_outcome(&query).await.unwrap();
    assert_eq!(cached.provenance(), Provenance::Cache);
    assert_eq!(cached.reusable(), rejected.reusable());
    assert_eq!(positive.call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn failure_responses_never_get_the_positive_cache_lifetime() {
    let query = make_a_query();
    // FORMERR, NOTIMP and REFUSED, with and without answer records.
    for rcode in [1, 4, 5] {
        for mut response in [
            nodata_response("example.com", 1, None),
            make_a_response([192, 0, 2, 1], 300),
        ] {
            response[3] = 0x80 | rcode;
            let upstream = Arc::new(MockUpstream::new(response));
            let forwarder =
                DnsForwarder::new(Arc::clone(&upstream) as _, test_cache(), test_router())
                    .with_cache_ttl(600);
            let first = forwarder.resolve_outcome(&query).await.unwrap();
            assert_eq!(first.expiry().ttl(), Duration::from_secs(60));
            assert_eq!(first.rendered()[3] & 0x0f, rcode);
            let cached = forwarder.resolve_outcome(&query).await.unwrap();
            assert_eq!(cached.provenance(), Provenance::Cache);
            assert_eq!(cached.rendered()[3] & 0x0f, rcode);
            assert_eq!(answer_count(cached.rendered()), 0);
            assert_eq!(upstream.call_count.load(Ordering::SeqCst), 1);
        }
    }
}

#[tokio::test]
async fn zero_ttl_answer_is_not_cached_when_upstream_ttls_are_kept() {
    let query = make_a_query();
    let upstream = Arc::new(MockUpstream::new(make_a_response([192, 0, 2, 1], 0)));
    let forwarder = DnsForwarder::new(Arc::clone(&upstream) as _, test_cache(), test_router())
        .with_cache_ttl(0);
    let first = forwarder
        .resolve_outcome(&query)
        .await
        .expect("first answer");
    let second = forwarder
        .resolve_outcome(&query)
        .await
        .expect("second answer");
    assert_eq!(upstream.call_count.load(Ordering::SeqCst), 2);
    assert!(!first.expiry().is_cacheable());
    assert!(!second.expiry().is_cacheable());
    assert_eq!(second.provenance(), Provenance::Upstream);
}

#[tokio::test]
async fn refused_zero_ttl_answer_keeps_failure_cache_lifetime() {
    let query = make_a_query();
    let mut refused = make_a_response([192, 0, 2, 1], 0);
    refused[3] = 0x85;
    let upstream = Arc::new(MockUpstream::new(refused));
    let forwarder = DnsForwarder::new(Arc::clone(&upstream) as _, test_cache(), test_router())
        .with_cache_ttl(0);

    let first = forwarder.resolve_outcome(&query).await.expect("first");
    assert_eq!(first.rendered()[3] & 0x0f, 5);
    assert_eq!(first.expiry().ttl(), Duration::from_secs(60));
    let second = forwarder.resolve_outcome(&query).await.expect("cached");
    assert_eq!(second.rendered()[3] & 0x0f, 5);
    assert_eq!(second.provenance(), Provenance::Cache);
    assert_eq!(upstream.call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn zero_ttl_root_null_additional_record_prevents_whole_wire_reuse() {
    let query = make_a_query();
    let mut response = make_a_response([192, 0, 2, 1], 300);
    response[10..12].copy_from_slice(&1_u16.to_be_bytes());
    // A root owner and empty NULL RDATA make this a valid 11-byte RR.
    response.extend_from_slice(&[0, 0, 10, 0, 1, 0, 0, 0, 0, 0, 0]);
    let upstream = Arc::new(MockUpstream::new(response.clone()));
    let forwarder = DnsForwarder::new(Arc::clone(&upstream) as _, test_cache(), test_router())
        .with_cache_ttl(0);

    let first = forwarder
        .resolve_outcome(&query)
        .await
        .expect("first answer");
    let second = forwarder
        .resolve_outcome(&query)
        .await
        .expect("second answer");
    assert_eq!(upstream.call_count.load(Ordering::SeqCst), 2);
    assert_eq!(first.rendered(), response);
    assert_eq!(second.rendered(), response);
    assert!(!first.expiry().is_cacheable());
    assert!(!second.expiry().is_cacheable());
}

#[tokio::test]
async fn rejected_failure_responses_keep_failure_cache_lifetimes() {
    use honk_config::dns::{DnsResponseAction, DnsResponseRouting};

    let query = make_a_query();
    let routing = DnsRouting {
        response: DnsResponseRouting {
            rules: Vec::new(),
            fallback: DnsResponseAction::Reject,
        },
        ..Default::default()
    };
    for (mut response, configured_ttl, expected_ttl) in [
        (nodata_response("example.com", 1, None), 600, 60),
        (make_a_response([192, 0, 2, 1], 0), 0, 60),
    ] {
        response[3] = 0x85;
        let upstream = Arc::new(MockUpstream::new(response));
        let forwarder = DnsForwarder::new(
            Arc::clone(&upstream) as _,
            test_cache(),
            Arc::new(DnsRouter::new(&routing).expect("router")),
        )
        .with_cache_ttl(configured_ttl);

        let first = forwarder
            .resolve_outcome(&query)
            .await
            .expect("rejected failure");
        assert_eq!(first.status(), OutcomeStatus::Rejected);
        assert_eq!(first.expiry().ttl(), Duration::from_secs(expected_ttl));
        assert_eq!(first.rendered()[3] & 0x0f, 0);
        assert_eq!(answer_count(first.rendered()), 0);

        let cached = forwarder
            .resolve_outcome(&query)
            .await
            .expect("cached rejection");
        assert_eq!(cached.provenance(), Provenance::Cache);
        assert_eq!(cached.reusable(), first.reusable());
        assert_eq!(upstream.call_count.load(Ordering::SeqCst), 1);
    }
}
