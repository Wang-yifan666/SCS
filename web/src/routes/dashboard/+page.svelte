<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import BrandMark from '../../lib/components/BrandMark.svelte';
	import DashboardIcon from '../../lib/components/DashboardIcon.svelte';
	import type { Profile } from '../../lib/api/auth';
	import {
		errorMessage as describeError,
		isAuthExpired,
		isPasswordChangeRequired
	} from '../../lib/api/client';
	import { homePathFor, ROLE_LABELS } from '../../lib/auth/roles';
	import { clearSession, requireSession } from '../../lib/auth/session';
	import {
		MOCK_COURSES,
		MOCK_PERIODS,
		MOCK_SCHEDULE,
		MOCK_STUDENT,
		MOCK_TERM,
		MOCK_TODOS,
		MOCK_WEEK_DAYS
	} from '../../lib/dashboard/mock-data';

	let user = $state<Profile | null>(null);
	let loadError = $state('');

	onMount(() => {
		void loadDashboard();
	});

	async function loadDashboard() {
		loadError = '';

		try {
			const session = await requireSession();
			if (!session) {
				await goto(resolve('/'), { replaceState: true });
				return;
			}
			if (session.user.must_change_password) {
				await goto(resolve('/change-password'), { replaceState: true });
				return;
			}
			if (session.user.kind !== 'STU') {
				await goto(resolve(homePathFor(session.user.kind)), { replaceState: true });
				return;
			}

			user = session.user;
		} catch (cause) {
			if (isAuthExpired(cause)) {
				clearSession();
				await goto(resolve('/'), { replaceState: true });
				return;
			}
			if (isPasswordChangeRequired(cause)) {
				await goto(resolve('/change-password'), { replaceState: true });
				return;
			}
			loadError = describeError(cause, '无法加载工作台，请稍后重试。');
		}
	}

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}

	const gradedCourses = MOCK_COURSES.filter((course) => course.score !== null);
	const pendingCount = MOCK_COURSES.length - gradedCourses.length;
	const totalCredits = MOCK_COURSES.reduce((sum, course) => sum + course.credits, 0);
	const gradedCredits = gradedCourses.reduce((sum, course) => sum + course.credits, 0);
	const pendingCredits = MOCK_COURSES.filter((course) => course.score === null).reduce(
		(sum, course) => sum + course.credits,
		0
	);
	const averageScore =
		gradedCourses.length === 0
			? null
			: gradedCourses.reduce((sum, course) => sum + (course.score ?? 0), 0) / gradedCourses.length;
	const averageScoreLabel = averageScore === null ? '—' : averageScore.toFixed(1);
	const creditProgress = totalCredits === 0 ? 0 : gradedCredits / totalCredits;
	const creditProgressLabel = Math.round(creditProgress * 100);
	const totalCreditsLabel = totalCredits.toFixed(1);
	const gradedCreditsLabel = gradedCredits.toFixed(1);

	const RING_RADIUS = 42;
	const RING_CIRCUMFERENCE = 2 * Math.PI * RING_RADIUS;

	const stats = [
		{
			label: '在修课程',
			value: String(MOCK_COURSES.length),
			unit: '门',
			detail: `共 ${totalCreditsLabel} 学分`,
			icon: 'book'
		},
		{
			label: '已出成绩',
			value: String(gradedCourses.length),
			unit: '门',
			detail: `还有 ${pendingCount} 门待录入`,
			icon: 'award'
		},
		{
			label: '当前均分',
			value: averageScoreLabel,
			unit: '分',
			detail: '按已出成绩课程计算',
			icon: 'trending'
		},
		{
			label: '待办事项',
			value: String(MOCK_TODOS.length),
			unit: '项',
			detail: '及时处理课程任务',
			icon: 'tasks'
		}
	] as const;

	const sectionLinks = [
		{ label: '本周课表', icon: 'calendar', href: '#schedule' },
		{ label: '成绩记录', icon: 'chart', href: '#grades' },
		{ label: '学业进度', icon: 'target', href: '#progress' },
		{ label: '待办事项', icon: 'tasks', href: '#tasks' }
	];

	const courseByCode = new Map(MOCK_COURSES.map((course) => [course.code, course]));
	const scheduleLookup = new Map(MOCK_SCHEDULE.map((slot) => [`${slot.day}-${slot.period}`, slot]));
	const scheduleGrid = MOCK_PERIODS.map((period) => ({
		...period,
		cells: MOCK_WEEK_DAYS.map((day) => {
			const slot = scheduleLookup.get(`${day}-${period.id}`);
			const course = slot ? courseByCode.get(slot.code) : undefined;
			return { day, slot, course };
		})
	}));
	const courseTone: Record<string, string> = {
		DB: 'border-accent/25 bg-primary/30',
		DS: 'border-accent/20 bg-accent/10',
		C: 'border-primary/50 bg-primary/20',
		LAB: 'border-accent/30 bg-accent/15'
	};
</script>

<svelte:head>
	<title>工作台 · SCS Student Course System</title>
</svelte:head>

{#if user}
	<div class="relative min-h-screen bg-midnight text-foreground">
		<div class="page-aura pointer-events-none absolute inset-0" aria-hidden="true"></div>
		<div class="page-grid pointer-events-none absolute inset-0" aria-hidden="true"></div>

		<div class="relative z-10 mx-auto flex min-h-screen w-full max-w-[1600px]">
			<aside
				aria-label="工作台侧边栏"
				class="hidden w-[272px] shrink-0 flex-col border-r border-line/70 bg-surface px-4 py-5 lg:sticky lg:top-0 lg:flex lg:h-screen lg:overflow-y-auto"
			>
				<BrandMark href="/dashboard" />

				<nav class="mt-8 flex flex-1 flex-col gap-1" aria-label="工作台导航">
					<p class="mb-2 px-3 text-[10px] font-semibold tracking-[0.2em] text-muted/60 uppercase">
						学生工作台
					</p>
					<a
						href={resolve('/dashboard')}
						aria-current="page"
						class="flex items-center gap-3 rounded-xl bg-accent/10 px-3 py-2.5 text-sm font-medium text-accent focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
					>
						<DashboardIcon name="home" class="h-[18px] w-[18px]" />
						工作台
					</a>
					{#each sectionLinks as link (link.label)}
						<a
							href={link.href}
							class="flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium text-muted transition-colors hover:bg-midnight/60 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
						>
							<DashboardIcon name={link.icon} class="h-[18px] w-[18px]" />
							{link.label}
						</a>
					{/each}
					<div class="my-3 border-t border-line/60"></div>
					<a
						href={resolve('/status')}
						class="flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium text-muted transition-colors hover:bg-midnight/60 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
					>
						<DashboardIcon name="status" class="h-[18px] w-[18px]" />
						系统状态
					</a>
				</nav>

				<div class="mt-auto rounded-2xl border border-line/70 bg-midnight/40 p-3">
					<div class="flex items-center gap-3">
						<span
							class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-primary/30 text-sm font-semibold text-foreground"
							aria-hidden="true"
						>
							{user.full_name.slice(0, 1)}
						</span>
						<div class="min-w-0 flex-1">
							<p class="truncate text-sm font-medium text-foreground">{user.full_name}</p>
							<p class="text-[11px] text-muted">{ROLE_LABELS[user.kind]} · {user.uid}</p>
						</div>
						<button
							type="button"
							onclick={signOut}
							aria-label="退出登录"
							title="退出登录"
							class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg text-muted transition-colors hover:bg-accent/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
						>
							<DashboardIcon name="logout" class="h-4 w-4" />
						</button>
					</div>
				</div>
			</aside>

			<div class="flex min-w-0 flex-1 flex-col">
				<header class="sticky top-0 z-30 border-b border-line/60 bg-midnight px-4 sm:px-8 lg:px-10">
					<div class="flex h-16 items-center justify-between gap-4">
						<div class="flex min-w-0 items-center gap-3">
							<div class="lg:hidden">
								<BrandMark href="/dashboard" />
							</div>
							<div class="hidden items-center gap-2 text-sm lg:flex">
								<span class="text-muted">SCS</span>
								<span class="text-muted/40">/</span>
								<span class="font-medium text-foreground">工作台</span>
							</div>
						</div>

						<div class="flex items-center gap-2 sm:gap-3">
							<a
								href={resolve('/change-password')}
								class="hidden rounded-lg px-2.5 py-1.5 text-xs font-medium text-muted transition-colors hover:bg-surface hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none sm:inline-flex"
							>
								修改密码
							</a>
							<span
								class="hidden items-center gap-1.5 rounded-full border border-accent/20 bg-accent/10 px-3 py-1.5 text-[11px] font-medium text-accent sm:inline-flex"
							>
								<span class="h-1.5 w-1.5 rounded-full bg-accent" aria-hidden="true"></span>
								演示数据
							</span>
							<button
								type="button"
								onclick={signOut}
								aria-label="退出登录"
								title="退出登录"
								class="flex h-10 w-10 items-center justify-center rounded-xl border border-line/70 text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none lg:hidden"
							>
								<DashboardIcon name="logout" class="h-[18px] w-[18px]" />
							</button>
						</div>
					</div>
				</header>

				<main class="flex-1 px-5 pt-6 pb-10 sm:px-8 lg:px-10 lg:pt-8 lg:pb-12">
					<div class="mx-auto w-full max-w-[1320px]">
						<section
							id="overview"
							class="relative scroll-mt-24 overflow-hidden rounded-3xl border border-line/70 bg-surface p-6 shadow-[var(--shadow-panel)] sm:p-8"
						>
							<div
								class="pointer-events-none absolute -top-32 -right-24 h-96 w-96 rounded-full border border-accent/15"
								aria-hidden="true"
							></div>
							<div
								class="pointer-events-none absolute -right-10 -bottom-32 h-72 w-72 rounded-full bg-primary/35 blur-3xl"
								aria-hidden="true"
							></div>

							<div class="relative z-10 max-w-3xl">
								<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
									Student Workspace
								</p>
								<h1
									class="mt-3 text-3xl leading-tight font-semibold tracking-[-0.03em] text-balance text-foreground sm:text-4xl"
								>
									欢迎回来，<span class="text-accent">{user.full_name}</span>
								</h1>
								<p class="mt-3 text-sm leading-6 text-muted sm:text-[15px]">
									{MOCK_TERM} · 这里汇总了你的课程、成绩和待办事项。
								</p>
								<div class="mt-6 flex flex-wrap items-center gap-3">
									<a
										href="#schedule"
										class="inline-flex h-10 items-center justify-center gap-2 rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none"
									>
										查看本周课表
										<span aria-hidden="true">→</span>
									</a>
									<a
										href="#grades"
										class="inline-flex h-10 items-center justify-center rounded-xl border border-accent/25 bg-accent/10 px-4 text-sm font-medium text-accent transition-colors hover:border-accent/40 hover:bg-accent/15 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
									>
										成绩记录
									</a>
								</div>
							</div>
						</section>

						<section
							aria-label="本学期数据概览"
							class="mt-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-4"
						>
							{#each stats as stat (stat.label)}
								<article class="rounded-2xl border border-line/70 bg-surface p-5">
									<div class="flex items-start justify-between gap-4">
										<p class="text-xs font-medium text-muted">{stat.label}</p>
										<span
											class="flex h-9 w-9 items-center justify-center rounded-xl border border-accent/15 bg-accent/10 text-accent"
										>
											<DashboardIcon name={stat.icon} class="h-[18px] w-[18px]" />
										</span>
									</div>
									<p class="mt-4 flex items-baseline gap-1.5">
										<span class="text-3xl font-semibold tracking-tight text-foreground">
											{stat.value}
										</span>
										<span class="text-xs text-muted">{stat.unit}</span>
									</p>
									<p class="mt-2 text-xs text-muted">{stat.detail}</p>
								</article>
							{/each}
						</section>

						<div class="mt-6 grid gap-6 xl:grid-cols-12">
							<section
								id="schedule"
								class="min-w-0 scroll-mt-24 rounded-3xl border border-line/70 bg-surface p-5 xl:col-span-8"
							>
								<div class="flex flex-wrap items-center justify-between gap-3">
									<div>
										<h2 class="text-base font-semibold text-foreground">本周课表</h2>
										<p class="mt-1 text-xs text-muted">周一至周五 · 6 个上课时段</p>
									</div>
									<span
										class="rounded-full border border-accent/20 bg-accent/10 px-3 py-1 text-[11px] font-medium text-accent"
									>
										课表
									</span>
								</div>

								<div class="mt-5 overflow-x-auto pb-1">
									<div class="grid min-w-[560px] grid-cols-[58px_repeat(5,minmax(0,1fr))] gap-2">
										<div aria-hidden="true"></div>
										{#each MOCK_WEEK_DAYS as day (day)}
											<div class="pb-1 text-center text-[11px] font-medium text-muted">{day}</div>
										{/each}

										{#each scheduleGrid as period (period.id)}
											<div
												class="flex min-h-24 flex-col justify-center rounded-xl border border-line/50 bg-midnight/30 px-2 py-2 text-center"
											>
												<span class="text-[11px] font-medium text-foreground">{period.label}</span>
												<span class="mt-0.5 text-[10px] text-muted">{period.time}</span>
											</div>
											{#each period.cells as cell (cell.day)}
												{#if cell.slot && cell.course}
													<div
														class="flex min-h-24 flex-col rounded-xl border p-2.5 text-left {courseTone[
															cell.course.code
														] ?? 'border-line/70 bg-midnight/30'}"
													>
														<p class="text-xs leading-4 font-medium text-foreground">
															{cell.course.title}
														</p>
														<p class="mt-auto pt-2 text-[10px] leading-3 text-muted">
															{cell.slot.room} · {cell.course.teacher}
														</p>
													</div>
												{:else}
													<div
														class="min-h-24 rounded-xl border border-dashed border-line/50 bg-midnight/20"
													></div>
												{/if}
											{/each}
										{/each}
									</div>
								</div>
								<p class="mt-2 text-[11px] text-muted sm:hidden">左右滑动查看完整课表</p>
							</section>

							<section
								id="progress"
								class="scroll-mt-24 rounded-3xl border border-line/70 bg-surface p-5 xl:col-span-4"
							>
								<div class="flex items-center justify-between gap-3">
									<h2 class="text-base font-semibold text-foreground">学业进度</h2>
									<span
										class="rounded-full border border-accent/20 bg-accent/10 px-3 py-1 text-[11px] font-medium text-accent"
									>
										本学期
									</span>
								</div>

								<div class="mt-5 flex items-center gap-5">
									<div class="relative h-32 w-32 shrink-0">
										<svg class="h-full w-full -rotate-90" viewBox="0 0 120 120" aria-hidden="true">
											<circle
												cx="60"
												cy="60"
												r={RING_RADIUS}
												fill="none"
												stroke="var(--color-line)"
												stroke-width="9"
											/>
											<circle
												cx="60"
												cy="60"
												r={RING_RADIUS}
												fill="none"
												stroke="var(--color-accent)"
												stroke-width="9"
												stroke-linecap="round"
												stroke-dasharray={RING_CIRCUMFERENCE}
												stroke-dashoffset={RING_CIRCUMFERENCE * (1 - creditProgress)}
											/>
										</svg>
										<div class="absolute inset-0 flex flex-col items-center justify-center">
											<span class="text-2xl font-semibold tracking-tight text-foreground">
												{creditProgressLabel}%
											</span>
											<span class="mt-1 text-[10px] text-muted">已出分学分</span>
										</div>
									</div>
									<div class="min-w-0">
										<p class="text-sm font-medium text-foreground">
											{gradedCreditsLabel} / {totalCreditsLabel}
										</p>
										<p class="mt-1 text-xs text-muted">学分已出分</p>
										<p class="mt-4 text-xs leading-5 text-muted">
											还有 {pendingCount} 门课程（{pendingCredits.toFixed(1)} 学分）待录入成绩。
										</p>
									</div>
								</div>

								<div class="mt-5 border-t border-line/60 pt-4">
									<p class="text-[10px] font-semibold tracking-[0.2em] text-muted/60 uppercase">
										学籍信息
									</p>
									<dl class="mt-3 space-y-2.5 text-xs">
										<div class="flex items-start justify-between gap-3">
											<dt class="text-muted">专业</dt>
											<dd class="text-right font-medium text-foreground">{MOCK_STUDENT.major}</dd>
										</div>
										<div class="flex items-start justify-between gap-3">
											<dt class="text-muted">行政班</dt>
											<dd class="text-right font-medium text-foreground">{MOCK_STUDENT.cohort}</dd>
										</div>
										<div class="flex items-start justify-between gap-3">
											<dt class="text-muted">辅导员</dt>
											<dd class="text-right font-medium text-foreground">
												{MOCK_STUDENT.advisor}
											</dd>
										</div>
									</dl>
								</div>
							</section>

							<section
								id="grades"
								class="scroll-mt-24 rounded-3xl border border-line/70 bg-surface p-5 xl:col-span-8"
							>
								<div class="flex flex-wrap items-center justify-between gap-3">
									<div>
										<h2 class="text-base font-semibold text-foreground">成绩记录</h2>
										<p class="mt-1 text-xs text-muted">已出分课程与待录入情况</p>
									</div>
									<span
										class="rounded-full border border-accent/20 bg-accent/10 px-3 py-1 text-[11px] font-medium text-accent"
									>
										均分 {averageScoreLabel}
									</span>
								</div>

								<div class="mt-4 divide-y divide-line/60">
									{#each MOCK_COURSES as course (course.code)}
										<div class="py-3.5 first:pt-0 last:pb-0">
											<div class="flex items-start justify-between gap-4">
												<div class="min-w-0">
													<p class="text-sm font-medium text-foreground">{course.title}</p>
													<p class="mt-1 text-xs text-muted">
														{course.teacher} · {course.credits.toFixed(1)} 学分
													</p>
													{#if course.score !== null}
														<div
															class="mt-2 h-1 w-full max-w-xs overflow-hidden rounded-full bg-midnight/50"
															aria-hidden="true"
														>
															<div
																class="h-full rounded-full bg-accent"
																style:width={`${course.score}%`}
															></div>
														</div>
													{/if}
												</div>
												{#if course.score !== null}
													<div class="text-right">
														<p class="text-xl font-semibold text-foreground tabular-nums">
															{course.score}
														</p>
														<p class="text-[10px] text-muted">分</p>
													</div>
												{:else}
													<span
														class="shrink-0 rounded-full border border-line/70 px-2.5 py-1 text-[11px] text-muted"
													>
														待录入
													</span>
												{/if}
											</div>
										</div>
									{/each}
								</div>
							</section>

							<section
								id="tasks"
								class="scroll-mt-24 rounded-3xl border border-line/70 bg-surface p-5 xl:col-span-4"
							>
								<div class="flex items-center justify-between gap-3">
									<h2 class="text-base font-semibold text-foreground">待办事项</h2>
									<span
										class="rounded-full border border-accent/20 bg-accent/10 px-3 py-1 text-[11px] font-medium text-accent"
									>
										{MOCK_TODOS.length} 项
									</span>
								</div>
								<ul class="mt-4 space-y-3">
									{#each MOCK_TODOS as todo (todo.title)}
										<li class="rounded-2xl border border-line/60 bg-midnight/30 p-3.5">
											<div class="flex items-start gap-3">
												<span
													class="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-accent"
													aria-hidden="true"
												></span>
												<div class="min-w-0 flex-1">
													<p class="text-sm leading-5 font-medium text-foreground">{todo.title}</p>
													<p class="mt-1 text-xs text-muted">{todo.detail}</p>
												</div>
												<span
													class="shrink-0 rounded-full border border-accent/20 bg-accent/10 px-2 py-0.5 text-[10px] text-accent"
												>
													{todo.tag}
												</span>
											</div>
										</li>
									{/each}
								</ul>
								<p class="mt-4 text-[11px] leading-5 text-muted">
									当前为界面演示数据，后续将接入真实课程与任务数据。
								</p>
							</section>
						</div>
					</div>
				</main>
			</div>
		</div>
	</div>
{:else if loadError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-2xl border border-line bg-surface p-6 text-center">
			<p role="alert" class="text-sm leading-6 text-danger">{loadError}</p>
			<div class="mt-5 flex flex-wrap items-center justify-center gap-3">
				<button
					type="button"
					onclick={() => void loadDashboard()}
					class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
				>
					重试
				</button>
				<button
					type="button"
					onclick={signOut}
					class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
				>
					返回登录
				</button>
			</div>
		</div>
	</main>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载工作台…
		</p>
	</main>
{/if}
