<script lang="ts">
	import { onMount } from 'svelte';
	import DashboardIcon from '../../../lib/components/DashboardIcon.svelte';
	import { errorMessage as describeError } from '../../../lib/api/client';
	import type {
		StudentEnrollment,
		StudentOverview,
		StudentScheduleEntry
	} from '../../../lib/api/student';
	import {
		getStudentEnrollments,
		getStudentOverview,
		getStudentSchedule
	} from '../../../lib/api/student';
	import {
		buildTodos,
		buildWeekSchedule,
		courseTone,
		formatTermLabel,
		summarizeCourses
	} from '../../../lib/dashboard/model';
	import { getStudentContext } from '../../../lib/student/context';
	import { redirectOnAuthFailure } from '../../../lib/student/session';

	const student = getStudentContext();
	const token = student.token;
	const user = $derived(student.user);

	let booting = $state(true);
	let overview = $state<StudentOverview | null>(null);
	let enrollments = $state<StudentEnrollment[]>([]);
	let schedule = $state<StudentScheduleEntry[]>([]);
	let loadError = $state('');

	onMount(() => {
		void loadDashboard();
	});

	async function loadDashboard() {
		loadError = '';
		booting = true;

		try {
			const [overviewData, enrollmentData, scheduleData] = await Promise.all([
				getStudentOverview(token),
				getStudentEnrollments(token),
				getStudentSchedule(token)
			]);
			overview = overviewData;
			enrollments = enrollmentData;
			schedule = scheduleData;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			loadError = describeError(cause, '无法加载工作台，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	const currentTerm = $derived(overview?.current_term ?? null);
	const currentCourses = $derived(
		currentTerm ? enrollments.filter((course) => course.tid === currentTerm.tid) : []
	);
	const summary = $derived(summarizeCourses(currentCourses));
	const todos = $derived(buildTodos(currentCourses));
	const termLabel = $derived(formatTermLabel(currentTerm));
	const currentSchedule = $derived(
		currentTerm ? schedule.filter((entry) => entry.tid === currentTerm.tid) : []
	);
	const weekSchedule = $derived(buildWeekSchedule(currentSchedule, new Date()));

	const RING_RADIUS = 42;
	const RING_CIRCUMFERENCE = 2 * Math.PI * RING_RADIUS;

	const stats = $derived([
		{
			label: '在修课程',
			value: String(summary.total),
			unit: '门',
			detail:
				summary.total === 0 ? '当前学期暂无选课' : `共 ${summary.totalCredits.toFixed(1)} 学分`,
			icon: 'book'
		},
		{
			label: '已出成绩',
			value: String(summary.graded),
			unit: '门',
			detail: summary.pending === 0 ? '本学期成绩均已出分' : `还有 ${summary.pending} 门待录入`,
			icon: 'award'
		},
		{
			label: '当前均分',
			value: summary.averageScoreLabel,
			unit: '分',
			detail: '按本学期已出成绩课程计算',
			icon: 'trending'
		},
		{
			label: '待办事项',
			value: String(todos.length),
			unit: '项',
			detail: '课程评价与成绩提醒',
			icon: 'tasks'
		}
	]);
</script>

<svelte:head>
	<title>工作台 · SCS Student Course System</title>
</svelte:head>

{#if booting}
	<div
		class="flex items-center justify-center rounded-3xl border border-line/70 bg-surface px-5 py-20 text-muted"
	>
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载工作台…
		</p>
	</div>
{:else if loadError}
	<div class="mx-auto w-full max-w-md rounded-3xl border border-line bg-surface p-6 text-center">
		<p role="alert" class="text-sm leading-6 text-danger">{loadError}</p>
		<button
			type="button"
			onclick={() => void loadDashboard()}
			class="mt-5 inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
		>
			重试
		</button>
	</div>
{:else if user}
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
				{#if currentTerm}
					{termLabel} · 这里汇总了你的课程、成绩和待办事项。
				{:else}
					当前没有进行中的学期，这里展示你的学籍信息和可用数据。
				{/if}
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

	<section aria-label="本学期数据概览" class="mt-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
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
					<p class="mt-1 text-xs text-muted">
						{#if weekSchedule.entryCount > 0}
							{weekSchedule.weekStart} 至 {weekSchedule.weekEnd} · {weekSchedule.courseCount} 门课程 · {weekSchedule.entryCount} 节课
						{:else if currentTerm}
							{weekSchedule.weekStart} 至 {weekSchedule.weekEnd} · 本周暂无排课
						{:else}
							当前没有进行中的学期
						{/if}
					</p>
				</div>
				<span
					class="rounded-full border border-accent/20 bg-accent/10 px-3 py-1 text-[11px] font-medium text-accent"
				>
					课表
				</span>
			</div>

			{#if weekSchedule.entryCount === 0}
				<div class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-10 text-center">
					<p class="text-sm text-muted">
						{currentTerm ? '本周暂无排课记录。' : '当前没有进行中的学期，暂无课表。'}
					</p>
				</div>
			{:else}
				<div class="mt-5 overflow-x-auto pb-1">
					<div
						class="grid gap-2"
						style={`min-width:${
							weekSchedule.weekDays.length > 5 ? 720 : 560
						}px;grid-template-columns:58px repeat(${weekSchedule.weekDays.length}, minmax(0, 1fr));`}
					>
						<div aria-hidden="true"></div>
						{#each weekSchedule.weekDays as day (day.index)}
							<div class="pb-1 text-center text-[11px] font-medium text-muted">
								{day.label}
							</div>
						{/each}

						{#each weekSchedule.periods as period (period.id)}
							<div
								class="flex min-h-24 flex-col justify-center rounded-xl border border-line/50 bg-midnight/30 px-2 py-2 text-center"
							>
								<span class="text-[11px] font-medium text-foreground">
									{period.label}
								</span>
								<span class="mt-0.5 text-[10px] text-muted">{period.time}</span>
							</div>
							{#each period.cells as cell (cell.day.index)}
								{#if cell.entries.length > 0}
									<div class="flex min-h-24 flex-col gap-2">
										{#each cell.entries as entry (entry.oid + '-' + entry.rid)}
											<div
												class="flex min-h-24 flex-1 flex-col rounded-xl border p-2.5 text-left {courseTone(
													entry.code
												)}"
											>
												<p class="text-xs leading-4 font-medium text-foreground">
													{entry.title}
												</p>
												<p class="mt-auto pt-2 text-[10px] leading-3 text-muted">
													{entry.rid} · {entry.teacher_name}
												</p>
											</div>
										{/each}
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
			{/if}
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
							stroke-dashoffset={RING_CIRCUMFERENCE * (1 - summary.creditProgress)}
						/>
					</svg>
					<div class="absolute inset-0 flex flex-col items-center justify-center">
						<span class="text-2xl font-semibold tracking-tight text-foreground">
							{summary.creditProgressLabel}%
						</span>
						<span class="mt-1 text-[10px] text-muted">已出分学分</span>
					</div>
				</div>
				<div class="min-w-0">
					<p class="text-sm font-medium text-foreground">
						{summary.gradedCredits.toFixed(1)} / {summary.totalCredits.toFixed(1)}
					</p>
					<p class="mt-1 text-xs text-muted">学分已出分</p>
					<p class="mt-4 text-xs leading-5 text-muted">
						{#if currentCourses.length === 0}
							当前学期暂无选课记录。
						{:else if summary.pending > 0}
							还有 {summary.pending} 门课程（{summary.pendingCredits.toFixed(1)} 学分）待录入成绩。
						{:else}
							本学期成绩均已录入。
						{/if}
					</p>
				</div>
			</div>

			<div class="mt-5 border-t border-line/60 pt-4">
				<p class="text-[10px] font-semibold tracking-[0.2em] text-muted/60 uppercase">学籍信息</p>
				<dl class="mt-3 space-y-2.5 text-xs">
					<div class="flex items-start justify-between gap-3">
						<dt class="text-muted">专业</dt>
						<dd class="text-right font-medium text-foreground">
							{overview?.major ?? '—'}
						</dd>
					</div>
					<div class="flex items-start justify-between gap-3">
						<dt class="text-muted">行政班</dt>
						<dd class="text-right font-medium text-foreground">
							{overview?.cohort_name ?? '—'}
						</dd>
					</div>
					<div class="flex items-start justify-between gap-3">
						<dt class="text-muted">辅导员</dt>
						<dd class="text-right font-medium text-foreground">
							{overview?.advisor_name ?? '—'}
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
					<p class="mt-1 text-xs text-muted">本学期课程与成绩</p>
				</div>
				<span
					class="rounded-full border border-accent/20 bg-accent/10 px-3 py-1 text-[11px] font-medium text-accent"
				>
					均分 {summary.averageScoreLabel}
				</span>
			</div>

			{#if currentCourses.length === 0}
				<div class="mt-4 rounded-2xl border border-dashed border-line/70 px-5 py-10 text-center">
					<p class="text-sm text-muted">当前学期暂无课程记录。</p>
				</div>
			{:else}
				<div class="mt-4 divide-y divide-line/60">
					{#each currentCourses as course (course.oid)}
						<div class="py-3.5 first:pt-0 last:pb-0">
							<div class="flex items-start justify-between gap-4">
								<div class="min-w-0">
									<p class="text-sm font-medium text-foreground">{course.title}</p>
									<p class="mt-1 text-xs text-muted">
										{course.teacher_name} · {course.credits.toFixed(1)} 学分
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
			{/if}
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
					{todos.length} 项
				</span>
			</div>
			{#if todos.length === 0}
				<div class="mt-4 rounded-2xl border border-dashed border-line/70 px-5 py-10 text-center">
					<p class="text-sm text-muted">当前没有待办事项。</p>
				</div>
			{:else}
				<ul class="mt-4 space-y-3">
					{#each todos as todo (todo.title)}
						<li class="rounded-2xl border border-line/60 bg-midnight/30 p-3.5">
							<div class="flex items-start gap-3">
								<span class="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-accent" aria-hidden="true"
								></span>
								<div class="min-w-0 flex-1">
									<p class="text-sm leading-5 font-medium text-foreground">
										{todo.title}
									</p>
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
			{/if}
		</section>
	</div>
{/if}
