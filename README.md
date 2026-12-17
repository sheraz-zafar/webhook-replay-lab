# webhook-replay-lab
Rust and WebAssembly reliability lab for duplicates, out-of-order webhooks, and transient retries.

## Different events, same action

Open the [live lab](https://sheraz-zafar.github.io/webhook-replay-lab/)
and choose **Different events, same action**. Event 11 updates the subscription
and queues an activation intent. Event 14 has a different delivery ID and a
newer revision, so its state update applies, but the same subscription and
billing period do not queue a second activation. Event 15 starts a new period
and queues a new intent. No email is sent.

Run the dependency-free regression tests:

```sh
rustc --edition 2021 --test lib.rs -o /tmp/webhook-replay-tests
/tmp/webhook-replay-tests
```

The lab is sequential and in memory. It does not prove behavior across workers
or restarts. In a real service, key the durable outbox intent by subscription,
period and action, enforce uniqueness, and write it in the same transaction
as the state change. Retries at the downstream consumer still need to be safe.

See [Stripe's duplicate event guidance](https://docs.stripe.com/webhooks#handle-duplicate-events)
for delivery-level deduplication and [AWS's transactional outbox guidance](https://docs.aws.amazon.com/prescriptive-guidance/latest/cloud-design-patterns/transactional-outbox.html)
for coordinating state changes with outgoing messages.
