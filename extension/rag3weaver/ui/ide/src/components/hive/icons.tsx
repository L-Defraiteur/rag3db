// **The icons a declared table may name** (29 November 2026): a column of the board names its icon by its lucide name
// (`board.json`, « icon »); the IDE draws only the icons of this registry, so that a table never pulls the whole set
// into the bundle. A name absent from it draws nothing.
import { Circle, CircleCheck, CircleDot, CircleDashed, Clock, Eye, GitMerge, GitPullRequest, Inbox, ListTodo, Search, type LucideIcon } from "lucide-react";

export const BOARD_ICONS: Record<string, LucideIcon> = {
  circle: Circle,
  "circle-check": CircleCheck,
  "circle-dot": CircleDot,
  "circle-dashed": CircleDashed,
  clock: Clock,
  eye: Eye,
  "git-merge": GitMerge,
  "git-pull-request": GitPullRequest,
  inbox: Inbox,
  "list-todo": ListTodo,
  search: Search,
};

export function BoardIcon({ name, className }: { name?: string; className?: string }) {
  const Icon = name ? BOARD_ICONS[name] : undefined;
  return Icon ? <Icon className={className} aria-hidden /> : null;
}
