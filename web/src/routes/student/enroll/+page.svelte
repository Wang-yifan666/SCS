<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Profile } from '../../../lib/api/auth';
	import {
		errorMessage as describeError,
		isAuthExpired,
		isPasswordChangeRequired
	} from '../../../lib/api/client';
	import type {
		AvailableOffering,
		StudentEnrollment,
		StudentOverview
	} from '../../../lib/api/student';
	import {
		dropCourse,
		enrollCourse,
		getAvailableOfferings,
		getStudentEnrollments,
		getStudentOverview
	} from '../../../lib/api/student';
	import { homePathFor } from '../../../lib/auth/roles';
	import { clearSession, requireSession } from '../../../lib/auth/session';
	import AppHeader from '../../../lib/components/AppHeader.svelte';
	import StudentNav from '../../../lib/components/StudentNav.svelte';
	import { canDropCourse, formatDateTime } from '../../../lib/student/model';

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let overview = $state<StudentOverview | null>(null);
	let available = $state<AvailableOffering[]>([]);
	let enrollments = $state<StudentEnrollment[]>([]);
	let notice = $state('');
	let error = $state('');
	let enrollingOid = $state<number | null>(null);
	let droppingOid = $state<number | null>(null);

	const currentTerm = $derived(overview?.current_term ?? null);
	const currentCourses = $derived(
		currentTerm ? enrollments.filter((course) => course.tid === currentTerm.tid) : []
	);
	const currentTermLabel = $derived(
		currentTerm
			? `${currentTerm.tid} · ${currentTerm.starts} 至 ${currentTerm.ends}`
			: '当前没有进行中的学期'
	);
	const busy = $derived(enrollingOid !== null || droppingOid !== null);

	onMount(() => {
		void boot();
	});

	async function redirectOnAuthFailure(cause: unknown): Promise<boolean> {
		if (isPasswordChangeRequired(cause)) {
			await goto(resolve('/change-password'), { replaceState: true });
			return true;
		}
		if (isAuthExpired(cause)) {
			clearSession();
			await goto(resolve('/'), { replaceState: true });
			return true;
		}
		return false;
	}

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}

	async function boot() {
		bootError = '';
		booting = true;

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

			const [overviewData, availableData, enrollmentData] = await Promise.all([
				getStudentOverview(session.token),
				getAvailableOfferings(session.token),
				getStudentEnrollments(session.token)
			]);
			token = session.token;
			overview = overviewData;
			available = availableData;
			enrollments = enrollmentData;
			user = session.user;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载选课信息，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	async function refreshLists() {
		const [availableData, enrollmentData] = await Promise.all([
			getAvailableOfferings(token),
			getStudentEnrollments(token)
		]);
		available = availableData;
		enrollments = enrollmentData;
	}

	async function handleEnroll(offering: AvailableOffering) {
		if (busy) return;
		notice = '';
		error = '';
		enrollingOid = offering.oid;

		try {
			try {
				const course = await enrollCourse(token, offering.oid);
				notice = `已选上《${course.title}》。`;
			} catch (cause) {
				if (await redirectOnAuthFailure(cause)) return;
				error = describeError(cause, '选课失败，请稍后重试。');
			}

			try {
				await refreshLists();
			} catch (cause) {
				if (await redirectOnAuthFailure(cause)) return;
				if (!error) error = '列表刷新失败，请刷新页面查看最新的选课结果。';
			}
		} finally {
			enrollingOid = null;
		}
	}

	async function handleDrop(course: StudentEnrollment) {
		if (busy) return;
		if (!window.confirm(`确定退掉《${course.title}》吗？退课后该课程将从本学期已选课程中移除。`)) {
			return;
		}
		notice = '';
		error = '';
		droppingOid = course.oid;

		try {
			try {
				const dropped = await dropCourse(token, course.oid);
				notice = `已退掉《${dropped.title}》。`;
			} catch (cause) {
				if (await redirectOnAuthFailure(cause)) return;
				error = describeError(cause, '退课失败，请稍后重试。');
			}

			try {
				await refreshLists();
			} catch (cause) {
				if (await redirectOnAuthFailure(cause)) return;
				if (!error) error = '列表刷新失败，请刷新页面查看最新的选课结果。';
			}
		} finally {
			droppingOid = null;
		}
	}

	function dropBlockedReason(course: StudentEnrollment): string {
		if (course.score !== null && course.stars !== null) return '已出分且已评价，不可退';
		if (course.score !== null) return '已出分，不可退';
		return '已评价，不可退';
	}
</script>

<svelte:head>
	<title>选课与退课 · SCS Student Course System</title>
	<meta name="description" content="学生选课与退课：查看可选教学班和本学期已选课程。" />
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载选课信息…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
				Student services
			</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载选课与退课</h1>
			<p role="alert" class="mt-3 text-sm leading-6 text-danger">{bootError}</p>
			<div class="mt-6 flex flex-wrap gap-3">
				<button
					type="button"
					onclick={() => void boot()}
					class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none"
				>
					重试
				</button>
				<button
					type="button"
					onclick={() => void signOut()}
					class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
				>
					返回登录
				</button>
			</div>
		</div>
	</main>
{:else if user}
	<div class="min-h-screen bg-midnight text-foreground">
		<div class="page-aura pointer-events-none fixed inset-0" aria-hidden="true"></div>
		<div class="page-grid pointer-events-none fixed inset-0" aria-hidden="true"></div>

		<div class="relative z-10 min-h-screen">
			<AppHeader {user} homeHref="/dashboard" />

			<main class="mx-auto w-full max-w-[1180px] px-5 py-7 sm:px-8 lg:py-10">
				<StudentNav active="enroll" />

				<header class="mt-6">
					<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
						Student services
					</p>
					<div class="mt-2 flex flex-wrap items-end justify-between gap-3">
						<h1 class="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
							选课与退课
						</h1>
						<p class="text-xs text-muted">当前学期：{currentTermLabel}</p>
					</div>
					<p class="mt-3 max-w-2xl text-sm leading-6 text-muted sm:text-[15px]">
						查看当前可选的教学班并完成选课；本学期未出分且未评价的课程可以退选。选退课时间窗、容量和先修要求以教务设置为准。
					</p>
					{#if currentTerm}
						<p class="mt-2 text-xs text-muted">
							选退课时间：{formatDateTime(currentTerm.opens)} 至 {formatDateTime(
								currentTerm.closes
							)}
						</p>
					{/if}
				</header>

				{#if notice}
					<div
						role="status"
						class="mt-5 rounded-2xl border border-success/30 bg-success/10 px-4 py-3 text-sm text-success"
					>
						{notice}
					</div>
				{/if}
				{#if error}
					<div
						role="alert"
						class="mt-5 rounded-2xl border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger"
					>
						{error}
					</div>
				{/if}

				<section
					aria-labelledby="available-heading"
					class="mt-6 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<div>
							<h2 id="available-heading" class="text-base font-semibold text-foreground">
								可选教学班
							</h2>
							<p class="mt-1 text-xs text-muted">
								仅显示当前时间窗内、仍有余额且满足先修要求的教学班。
							</p>
						</div>
						<span
							class="rounded-full border border-accent/20 bg-accent/10 px-3 py-1 text-[11px] font-medium text-accent"
						>
							{available.length} 个
						</span>
					</div>

					{#if available.length === 0}
						<div
							class="mt-4 rounded-2xl border border-dashed border-line/70 px-5 py-10 text-center"
						>
							<p class="text-sm text-muted">当前没有可选教学班。</p>
							<p class="mt-1 text-xs text-muted/80">可能不在选退课时间窗内，或暂无可选名额。</p>
						</div>
					{:else}
						<ul class="mt-4 space-y-3">
							{#each available as offering (offering.oid)}
								<li
									class="rounded-2xl border border-line/60 bg-midnight/30 p-4 transition-colors hover:border-accent/25"
								>
									<div class="flex flex-wrap items-start justify-between gap-4">
										<div class="min-w-0 flex-1">
											<div class="flex flex-wrap items-center gap-2">
												<h3 class="text-sm font-semibold text-foreground">
													{offering.title}
												</h3>
												<span
													class="rounded-full border border-line/70 px-2 py-0.5 font-mono text-[10px] text-muted"
												>
													{offering.code}
												</span>
												<span class="text-[11px] text-muted">
													{offering.section_no} 班 · {offering.teacher_name}
												</span>
											</div>
											<div
												class="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted"
											>
												<span>{offering.credits.toFixed(1)} 学分</span>
												<span>已选 {offering.taken} / 容量 {offering.capacity}</span>
												<span>余量 {offering.free_seats}</span>
											</div>
											<div class="mt-3 flex items-center gap-3">
												<div
													class="h-1.5 w-full max-w-xs overflow-hidden rounded-full bg-midnight/70"
													aria-hidden="true"
												>
													<div
														class="h-full rounded-full bg-accent/70"
														style:width={`${Math.min(100, Math.max(0, offering.fill_pct))}%`}
													></div>
												</div>
												<span class="text-[10px] text-muted">
													已占 {offering.fill_pct.toFixed(0)}%
												</span>
											</div>
										</div>
										<button
											type="button"
											onclick={() => void handleEnroll(offering)}
											disabled={busy || offering.free_seats <= 0}
											aria-label={`选课：${offering.title}（${offering.section_no} 班）`}
											class="inline-flex h-9 shrink-0 items-center justify-center rounded-xl bg-primary px-4 text-xs font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
										>
											{enrollingOid === offering.oid
												? '选课中…'
												: offering.free_seats <= 0
													? '已满'
													: '选课'}
										</button>
									</div>
								</li>
							{/each}
						</ul>
					{/if}
				</section>

				<section
					aria-labelledby="current-heading"
					class="mt-6 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<div>
							<h2 id="current-heading" class="text-base font-semibold text-foreground">
								本学期已选课程
							</h2>
							<p class="mt-1 text-xs text-muted">
								只有未出分且未评价的课程可以退选；已有成绩或评价的课程需保留。
							</p>
						</div>
						<span
							class="rounded-full border border-line/70 bg-midnight/40 px-3 py-1 text-[11px] font-medium text-muted"
						>
							{currentCourses.length} 门
						</span>
					</div>

					{#if currentCourses.length === 0}
						<div
							class="mt-4 rounded-2xl border border-dashed border-line/70 px-5 py-10 text-center"
						>
							<p class="text-sm text-muted">
								{currentTerm ? '当前学期暂无已选课程。' : '当前没有进行中的学期。'}
							</p>
						</div>
					{:else}
						<ul class="mt-4 divide-y divide-line/60">
							{#each currentCourses as course (course.oid)}
								<li
									class="flex flex-wrap items-center justify-between gap-4 py-4 first:pt-0 last:pb-0"
								>
									<div class="min-w-0 flex-1">
										<div class="flex flex-wrap items-center gap-2">
											<h3 class="text-sm font-semibold text-foreground">{course.title}</h3>
											<span
												class="rounded-full border border-line/70 px-2 py-0.5 font-mono text-[10px] text-muted"
											>
												{course.code}
											</span>
										</div>
										<p class="mt-1.5 text-xs text-muted">
											{course.teacher_name} · {course.credits.toFixed(1)} 学分
										</p>
										<div class="mt-2 flex flex-wrap items-center gap-2">
											<span
												class="rounded-full border px-2 py-0.5 text-[10px] {course.score !== null
													? 'border-success/30 bg-success/10 text-success'
													: 'border-line/70 bg-midnight/40 text-muted'}"
											>
												{course.score !== null ? `已出分 ${course.score}` : '待出分'}
											</span>
											<span
												class="rounded-full border px-2 py-0.5 text-[10px] {course.stars !== null
													? 'border-accent/30 bg-accent/10 text-accent'
													: 'border-line/70 bg-midnight/40 text-muted'}"
											>
												{course.stars !== null ? `已评价 ${course.stars} 星` : '未评价'}
											</span>
										</div>
									</div>
									{#if canDropCourse(course)}
										<button
											type="button"
											onclick={() => void handleDrop(course)}
											disabled={busy}
											aria-label={`退课：${course.title}`}
											class="inline-flex h-9 shrink-0 items-center justify-center rounded-xl border border-danger/40 bg-danger/10 px-4 text-xs font-medium text-danger transition-colors hover:border-danger/60 hover:bg-danger/15 focus-visible:ring-2 focus-visible:ring-danger/40 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
										>
											{droppingOid === course.oid ? '退课中…' : '退课'}
										</button>
									{:else}
										<span class="shrink-0 text-[11px] text-muted">
											{dropBlockedReason(course)}
										</span>
									{/if}
								</li>
							{/each}
						</ul>
					{/if}
				</section>
			</main>
		</div>
	</div>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载选课信息…
		</p>
	</main>
{/if}
