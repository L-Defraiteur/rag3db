# Forward a local message stream

This pattern connects an in-memory topic to a run inbox. A host that already
provides the event reader and publisher can mount the drain graph on its
reactor. It subscribes to `handoff.requests` and sends each message body to
the run named by `recipient`. To route the next messages elsewhere, change
`recipient='reviewer'` in the declaration and mount the edited graph. The
event payload cannot choose the destination. The outbound event identifies
the sending graph run.

Subscribe the destination before publishing. Use a dedicated input topic:
listening to the global `messages` topic would feed outbound messages back
into the route. The cursor is local to the bus and this route. Concurrent
independent consumers need distinct cursor names. The bounded bus has no
durable delivery guarantee, retry or acknowledgement.

The example uses a host-provided reactor. It does not expose a sending tool
to ordinary backends, change their node policies, start another agent turn,
or connect to an external session.
