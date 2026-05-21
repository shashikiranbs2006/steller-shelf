import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Lock, ShieldCheck } from "lucide-react";

const deals = [
  { id: "E-118", value: "$2,400", status: "Locked", days: 4 },
  { id: "E-117", value: "$650", status: "Pending review", days: 1 },
  { id: "E-116", value: "$11,200", status: "Released", days: 0 },
];

export function Panel() {
  return (
    <Card>
      <CardHeader>
        <div className="flex items-center gap-2">
          <Lock className="h-5 w-5 text-brand" />
          <CardTitle>Escrows</CardTitle>
        </div>
      </CardHeader>
      <CardContent className="space-y-2">
        {deals.map((d) => (
          <div key={d.id} className="flex items-center justify-between rounded-xl border border-brand-border px-3 py-2 text-sm">
            <div className="font-mono">{d.id}</div>
            <div>{d.value}</div>
            <div className="text-xs uppercase tracking-widest text-brand-ink/60">{d.status}</div>
            <Button size="sm" variant="ghost">
              <ShieldCheck className="h-4 w-4" /> Release
            </Button>
          </div>
        ))}
      </CardContent>
    </Card>
  );
}
