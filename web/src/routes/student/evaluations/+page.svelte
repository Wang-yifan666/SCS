<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Profile } from '../../../lib/api/auth';
	import {
		ApiError,
		errorMessage as describeError,
		isAuthExpired,
		isPasswordChangeRequired
	} from '../../../lib/api/client';
	import type { StudentEnrollment, StudentOverview } from '../../../lib/api/student';
	import {
		createEvaluation,
		getStudentEnrollments,
		getStudentOverview
	} from '../../../lib/api/student';
	import { homePathFor } from '../../../lib/auth/roles';
	import { clearSession, requireSession } from '../../../lib/auth/session';
	import AppHeader from '../../../lib/components/AppHeader.svelte';
	import StudentNav from '../../../lib/components/StudentNav.svelte';
	import { groupEnrollmentsByTerm } from '../../../lib/student/model';

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let overview = $state<StudentOverview | null>(null);
	let enrollments = $state<StudentEnrollment[]>([]);
	let notice = $state('');
	let error = $state('');
	let evaluatingOid = $state<number | null>(null);
	let rating = $state(0);
	let remark = $state('');
	let submittingOid = $state<number | null>(null);

	const currentTerm = $derived(overview?.current_term ?? null);
	const groups = $derived(groupEnrollmentsByTerm(enrollments, currentTerm?.tid ?? null));
	const currentTermLabel = $derived(
		currentTerm
			? `${currentTerm.tid} · ${currentTerm.starts} 至 ${currentTerm.ends}`
			: '当前没有进行中的学期'
	);
	const busy = $derived(submittingOid !== null);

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

			const [overviewData, enrollmentData] = await Promise.all([
				getStudentOverview(session.token),
				getStudentEnrollments(session.token)
			]);
			token = session.token;
			overview = overviewData;
			enrollments = enrollmentData;
			user = session.user;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载课程评价，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	async function refreshEnrollments() {
		enrollments = await getStudentEnrollments(token);
	}

	function openEvaluation(course: StudentEnrollment) {
		if (busy) return;
		error = '';
		evaluatingOid = course.oid;
		rating = 0;
		remark = '';
	}

	function cancelEvaluation() {
		if (busy) return;
		error = '';
		evaluatingOid = null;
		rating = 0;
		remark = '';
	}

	async function handleSubmit(course: StudentEnrollment) {
		if (busy || evaluatingOid !== course.oid) return;
		if (rating < 1 || rating > 5) {
			error = '请选择 1–5 星评分。';
			return;
		}
		const trimmed = remark.trim();
		if (trimmed.length > 300) {
			error = '评价内容不能超过 300 个字符。';
			return;
		}

		notice = '';
		error = '';
		submittingOid = course.oid;

		try {
			try {
				await createEvaluation(
					token,
					trimmed
						? { oid: course.oid, stars: rating, remark: trimmed }
						: { oid: course.oid, stars: rating }
				);
				notice = `已提交《${course.title}》的评价。`;
				evaluatingOid = null;
				rating = 0;
				remark = '';
			} catch (cause) {
				if (await redirectOnAuthFailure(cause)) return;
				error = describeError(cause, '提交评价失败，请稍后重试。');
				if (cause instanceof ApiError && cause.code === 'ALREADY_EVALUATED') {
					evaluatingOid = null;
					rating = 0;
					remark = '';
					await refreshEnrollments().catch(() => {});
				}
				return;
			}

			try {
				await refreshEnrollments();
			} catch (cause) {
				if (await redirectOnAuthFailure(cause)) return;
				error = '评价已提交，但刷新课程列表失败，请刷新页面查看。';
			}
		} finally {
			submittingOid = null;
		}
	}
</script>

<svelte:head>
	<title>课程评价 · SCS Student Course System</title>
	<meta name="description" content="学生课程评价：为已选课程提交评分与评价内容。" />
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载课程评价…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
				Student services
			</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载课程评价</h1>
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
				<StudentNav active="evaluations" />

				<header class="mt-6">
					<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
						Student services
					</p>
					<h1 class="mt-2 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
						课程评价
					</h1>
					<p class="mt-3 max-w-2xl text-sm leading-6 text-muted sm:text-[15px]">
						为已选课程提交 1–5
						星评分和可选评价内容。每门课程只能评价一次，提交后不可修改；当前学期和其他学期的已选课程都会列出。
					</p>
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

				{#if groups.length === 0}
					<section
						class="mt-6 rounded-3xl border border-dashed border-line/70 bg-surface px-5 py-12 text-center"
					>
						<p class="text-sm text-muted">暂无已选课程，暂时不能评价。</p>
						<p class="mt-1 text-xs text-muted/80">请先到“选课与退课”选择教学班。</p>
					</section>
				{:else}
					<div class="mt-6 space-y-6">
						{#each groups as group (group.tid)}
							<section
								aria-labelledby={`term-${group.tid}`}
								class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
							>
								<div class="flex flex-wrap items-center justify-between gap-3">
									<div>
										<h2 id={`term-${group.tid}`} class="text-base font-semibold text-foreground">
											{group.current ? '本学期' : '其他学期'} · {group.tid}
										</h2>
										<p class="mt-1 text-xs text-muted">
											{group.current ? currentTermLabel : `历史学期 ${group.tid}`}
										</p>
									</div>
									<span
										class="rounded-full border border-line/70 bg-midnight/40 px-3 py-1 text-[11px] font-medium text-muted"
									>
										{group.courses.length} 门
									</span>
								</div>

								<ul class="mt-4 divide-y divide-line/60">
									{#each group.courses as course (course.oid)}
										<li class="py-4 first:pt-0 last:pb-0">
											<div class="flex flex-wrap items-start justify-between gap-4">
												<div class="min-w-0 flex-1">
													<div class="flex flex-wrap items-center gap-2">
														<h3 class="text-sm font-semibold text-foreground">
															{course.title}
														</h3>
														<span
															class="rounded-full border border-line/70 px-2 py-0.5 font-mono text-[10px] text-muted"
														>
															{course.code}
														</span>
														<span class="text-[11px] text-muted">
															{course.teacher_name} · {course.credits.toFixed(1)} 学分
														</span>
													</div>
													<div class="mt-2 flex flex-wrap items-center gap-2">
														<span
															class="rounded-full border px-2 py-0.5 text-[10px] {course.score !==
															null
																? 'border-success/30 bg-success/10 text-success'
																: 'border-line/70 bg-midnight/40 text-muted'}"
														>
															{course.score !== null ? `已出分 ${course.score}` : '待出分'}
														</span>
														{#if course.stars !== null}
															<span
																class="inline-flex items-center gap-1 rounded-full border border-accent/30 bg-accent/10 px-2 py-0.5 text-[10px] text-accent"
																aria-label={`已评价 ${course.stars} 星`}
															>
																<span aria-hidden="true" class="tracking-tight">
																	{#each [1, 2, 3, 4, 5] as star (star)}
																		<span
																			class={star <= course.stars ? 'text-accent' : 'text-muted/40'}
																		>
																			★
																		</span>
																	{/each}
																</span>
																已评价 {course.stars} 星
															</span>
														{:else}
															<span
																class="rounded-full border border-line/70 bg-midnight/40 px-2 py-0.5 text-[10px] text-muted"
															>
																未评价
															</span>
														{/if}
													</div>
												</div>

												{#if course.stars === null && evaluatingOid !== course.oid}
													<button
														type="button"
														onclick={() => openEvaluation(course)}
														disabled={busy}
														aria-label={`评价：${course.title}`}
														class="inline-flex h-9 shrink-0 items-center justify-center rounded-xl bg-primary px-4 text-xs font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
													>
														评价课程
													</button>
												{/if}
											</div>

											{#if course.stars === null && evaluatingOid === course.oid}
												<form
													class="mt-4 rounded-2xl border border-accent/25 bg-midnight/40 p-4"
													onsubmit={(event) => {
														event.preventDefault();
														void handleSubmit(course);
													}}
												>
													<fieldset disabled={busy}>
														<legend class="text-xs font-medium text-foreground">评分</legend>
														<div class="mt-2 flex flex-wrap items-center gap-1.5">
															{#each [1, 2, 3, 4, 5] as value (value)}
																<button
																	type="button"
																	onclick={() => (rating = value)}
																	aria-label={`${value} 星`}
																	aria-pressed={rating === value}
																	class="flex h-9 w-9 items-center justify-center rounded-lg border text-lg transition-colors focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none {rating >=
																	value
																		? 'border-accent/40 bg-accent/15 text-accent'
																		: 'border-line/70 bg-midnight/40 text-muted/50 hover:text-accent'}"
																>
																	<span aria-hidden="true">★</span>
																</button>
															{/each}
															<span class="ml-2 text-xs text-muted">
																{rating > 0 ? `${rating} 星` : '请选择 1–5 星'}
															</span>
														</div>
													</fieldset>

													<div class="mt-4">
														<label
															for={`remark-${course.oid}`}
															class="text-xs font-medium text-foreground"
														>
															评价内容（选填）
														</label>
														<textarea
															id={`remark-${course.oid}`}
															bind:value={remark}
															maxlength="300"
															rows="3"
															disabled={busy}
															placeholder="写下你的课程体验（最多 300 个字符）"
															class="mt-2 w-full rounded-xl border border-line/70 bg-midnight/50 px-3 py-2 text-sm text-foreground placeholder:text-muted/50 focus:border-accent/50 focus-visible:ring-2 focus-visible:ring-accent/30 focus-visible:outline-none disabled:opacity-60"
														></textarea>
														<p class="mt-1 text-right text-[10px] text-muted">
															{remark.length}/300
														</p>
													</div>

													<div class="mt-3 flex flex-wrap gap-2">
														<button
															type="submit"
															disabled={busy}
															class="inline-flex h-9 items-center justify-center rounded-xl bg-primary px-4 text-xs font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
														>
															{submittingOid === course.oid ? '提交中…' : '提交评价'}
														</button>
														<button
															type="button"
															onclick={cancelEvaluation}
															disabled={busy}
															class="inline-flex h-9 items-center justify-center rounded-xl border border-line px-4 text-xs font-medium text-muted transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
														>
															取消
														</button>
													</div>
												</form>
											{/if}
										</li>
									{/each}
								</ul>
							</section>
						{/each}
					</div>
				{/if}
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
			正在加载课程评价…
		</p>
	</main>
{/if}
