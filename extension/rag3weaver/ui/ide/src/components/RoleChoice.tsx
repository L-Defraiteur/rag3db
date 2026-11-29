import { useState } from "react";
import { Button } from "@/components/ui/button";
import { setRole } from "@/lib/host";

// **A role whose models do not resolve, as a gesture** (« À intervenir », 29 November 2026: a slip in `roles.json`
// never passes in silence). The line offers the models that do resolve, or « le défaut » (an empty list gives the role
// back to the model its default names); the host writes the user's `roles.json` on her yes only. Marker of a witness:
// `[data-action="role"][data-role]`.

export function RoleChoice({ role, resolvable, onWritten }: { role: string; resolvable: string[]; onWritten: () => void }) {
  const [choice, setChoice] = useState("");
  const [error, setError] = useState<string | null>(null);
  const write = () => {
    setError(null);
    setRole(role, choice === "" ? [] : [choice]).then(onWritten, (e: Error) => setError(e.message));
  };
  return (
    <span className="inline-flex items-center gap-2" data-action="role" data-role={role}>
      <select className="rounded border bg-background px-2 py-0.5 text-sm" value={choice} onChange={(e) => setChoice(e.target.value)} aria-label={`Le modèle du rôle ${role}`}>
        <option value="">le défaut</option>
        {resolvable.map((m) => (
          <option key={m} value={m}>
            {m}
          </option>
        ))}
      </select>
      <Button size="sm" onClick={write}>
        Écrire
      </Button>
      {error ? <span className="text-destructive text-xs" role="alert">{error}</span> : null}
    </span>
  );
}
