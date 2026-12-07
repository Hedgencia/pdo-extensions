// The screen of the example extension. `react` is PDO's own, shared through an
// import map: it is left out of the bundle (see ui/build.mjs).
import { useEffect, useState } from "react";

export function ExamplePage({ extension }) {
  const [hello, setHello] = useState(null);

  useEffect(() => {
    fetch(`/ext/${extension.id}/hello`)
      .then((response) => response.json())
      .then(setHello)
      .catch(() => setHello({ message: "The extension did not answer." }));
  }, [extension.id]);

  return (
    <main style={{ padding: 24 }}>
      <h1>Example extension</h1>
      <p>{hello ? hello.message : "Loading…"}</p>
      {hello && hello.version && (
        <p>
          Version {hello.version}, {hello.events_seen} events seen.
        </p>
      )}
    </main>
  );
}
