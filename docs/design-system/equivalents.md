# Equivalents

Which component serves the same job in each UI crate, one row per intent.
`rv2-isa find` groups a row's members into one answer, printed as its
lowest-tier member with the others as alternatives, and `rv2-isa show` lists
them. Decisions in
[`../architecture/006-rv2-shadcn-and-library-index.md`](../architecture/006-rv2-shadcn-and-library-index.md).

Hand-kept, because only a person can judge that two components serve the
same job. The rules, checked by `rv2-isa index --check`:

- A cell holds zero or more root components of that column's crate,
  comma-separated, or `—`. Parts are never named; they ride with their root.
  A block's sub-component (`login_01::login_form::LoginForm`) is the root of
  its own module, so it may be named.
  A name two modules of one crate share is written `module::Name`.
- When the `rv2-ui` cell is filled, the intent is that instruction's intent in
  the Instructions table of
  [`../architecture/003-ui-semantic-isa.md`](../architecture/003-ui-semantic-isa.md),
  word for word.
- `tooling/isa/unmapped-ratchet.txt` counts, per crate, the roots in no row.
  The count may only fall; each crate's page under [`library/`](library/)
  lists its unmapped roots.

| intent | rv2-ui | rv2-kit | rv2-shadcn | rv2-affect |
|---|---|---|---|---|
| Do something | Button | — | Button, ButtonGroup, ModalButton | Button, IconButton |
| Enter a value | TextField, TextArea, Select, Input | — | Input, InputGroup, Textarea, Select, NativeSelect, RadioGroup, Slider, SearchForm | TextField, TextArea, Select, NumberInput |
| Pick from many | CommandSelect | MultiSelectLookup | Combobox, Command | FilterMenu, TagInput |
| Toggle a facet | Checkbox | — | Checkbox, Switch, Toggle | Checkbox, Switch |
| Contain | Card, Section, Container, Grid, Divider | — | Card, Separator, ScrollArea, AspectRatio, Item | Card, Separator, ScrollArea |
| Label a custom control | FieldShell | — | Field, Label, Form | FormField |
| Signal | Badge, Swatch | — | Badge, Marker | Badge |
| Report state | EmptyState, Skeleton, ErrorBanner | — | Empty, Skeleton, Spinner, Alert, Progress | EmptyState, skeleton::Skeleton, Spinner, ThinkingLoader |
| Navigate | ProductHeader, NavigationRail, ProcessRail, Footer | — | Breadcrumb, Pagination, NavigationMenu, Menubar, Sidebar, dashboard_01::site_header::SiteHeader, sidebar_16::site_header::SiteHeader | Breadcrumb, Pagination, StepRail |
| Number a step | StepMarker | StepProgressList | — | ProgressTracker |
| Report a figure | StatStrip, ResultPanel, Meter, SplitBar | MetricTile, PartOfTotalCard | SectionCards | — |
| Show a trend | Sparkline | MetricTrendCard, SeriesTrendChart | AreaChart, LineChart, BarChart, ChartContainer, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, ChartAreaInteractive | — |
| Narrow one view | SegmentedControl | — | Tabs, ToggleGroup | SegmentedControl, ToggleGroup |
| Ask before acting | Dialog, ConfirmDialog | — | Dialog, AlertDialog, ModalFrame | Dialog |
| Tell after acting | ToastProvider, Toaster | NoticeHost | Toaster, Toast | NotificationStack |
| Offer more | Popover, RowMenu, HelpTip | QuickActionPalette | Popover, DropdownMenu, ContextMenu, HoverCard, Tooltip, Positioner | Popover, DropdownMenu, ContextMenu, HoverCard, Tooltip |
| Queue work for someone | AttentionQueue | DecisionReviewQueue, PendingDecisionStack | — | DecisionInbox |
| Show an edit | RedlineDiff | InlineEditReview | — | ChangeSummary |
| Pick a date or a time | — | PeriodPicker | Calendar, DatePicker | DatePicker, TimePicker |
| Show a person | — | — | Avatar | Avatar |
| Rate or react | — | — | — | Rating, ReactionBar |
| Show code | — | — | — | CodeBlock |
| Enter a one-time code | — | — | InputOTP, InputOTPGroup, InputOTPSlot, InputOTPSeparator | OtpInput |
| Pick a colour | — | — | — | ColorPicker |
| Show a keyboard shortcut | — | — | Kbd | kbd::Kbd |
| Split a view into resizable panels | — | — | ResizablePanelGroup, ResizablePanel, ResizableHandle | ResizablePanelGroup, ResizablePanel, ResizableHandle |
| Browse a hierarchy | — | AgentFolderBrowser | — | TreeView |
| Upload a file | — | FileDropArea | Attachment | — |
| Draft a message | — | InlineDraftingAssistant | — | EmailDraft |
| Discuss a record | — | AnnotationSidebar | — | CommentThread |
| Act on a message | — | — | — | MessageActions |
| Show an agent's tool call | — | — | — | ToolCallCard |
| Recommend a next step | — | — | — | SmartRecommendation, TipsPanel |
| Pick a model | — | ModelSelector | — | — |
| Ask an assistant | — | PromptInputBar, KeyboardPromptInput | — | — |
| Open a person's menu | — | — | NavUser | ProfileMenu |
| Theme a page | — | — | ShadcnTheme | Rv2Theme |
| Slide a panel in from the edge | — | — | Sheet, Drawer | — |
| Collapse a section | — | — | Accordion, Collapsible | — |
| Show records in a table | — | — | Table, DataTable | — |
| Page through slides | — | — | Carousel | — |
| Show a chat conversation | — | — | MessageScroller, Message, Bubble | — |
| Show an icon | — | — | ArrowLeftIcon, ArrowRightIcon, CheckIcon, ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, ChevronsUpDownIcon, CircleAlertIcon, CircleCheckIcon, CircleIcon, FileIcon, GripVerticalIcon, IconFrame, InfoIcon, Loader2Icon, MinusIcon, MoreHorizontalIcon, OctagonXIcon, PanelLeftIcon, SearchIcon, TriangleAlertIcon, XIcon | — |
| Set the reading direction | — | — | DirectionProvider | — |
| Sign in to an account (login screen) | — | — | Login01, Login02, Login03, Login04, Login05, login_01::login_form::LoginForm, login_02::login_form::LoginForm, login_03::login_form::LoginForm, login_04::login_form::LoginForm, login_05::login_form::LoginForm | — |
| Create an account (sign-up screen) | — | — | Signup01, Signup02, Signup03, Signup04, Signup05, signup_01::signup_form::SignupForm, signup_02::signup_form::SignupForm, signup_03::signup_form::SignupForm, signup_04::signup_form::SignupForm, signup_05::signup_form::SignupForm | — |
| Lay out an app around a sidebar | — | — | Sidebar01, dashboard_01::app_sidebar::AppSidebar, Sidebar02, Sidebar03, Sidebar04, Sidebar05, Sidebar06, Sidebar07, Sidebar08, Sidebar09, Sidebar10, Sidebar11, Sidebar12, Sidebar13, Sidebar14, Sidebar15, Sidebar16, sidebar_01::app_sidebar::AppSidebar, sidebar_02::app_sidebar::AppSidebar, sidebar_03::app_sidebar::AppSidebar, sidebar_04::app_sidebar::AppSidebar, sidebar_05::app_sidebar::AppSidebar, sidebar_06::app_sidebar::AppSidebar, sidebar_07::app_sidebar::AppSidebar, sidebar_08::app_sidebar::AppSidebar, sidebar_09::app_sidebar::AppSidebar, sidebar_10::app_sidebar::AppSidebar, sidebar_11::app_sidebar::AppSidebar, sidebar_12::app_sidebar::AppSidebar, sidebar_14::app_sidebar::AppSidebar, sidebar_16::app_sidebar::AppSidebar, SidebarLeft, SidebarRight, sidebar_06::nav_main::NavMain, sidebar_07::nav_main::NavMain, sidebar_08::nav_main::NavMain, NavProjects, NavSecondary, NavActions, NavFavorites, NavWorkspaces, NavIconView, TeamSwitcher, VersionSwitcher, SidebarOptInForm, Calendars, SettingsDialog | — |
| Lay out a dashboard | — | — | Dashboard01 | — |
