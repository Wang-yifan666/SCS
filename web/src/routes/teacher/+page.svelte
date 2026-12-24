<script lang="ts">
	import { onMount } from 'svelte';
	import type { Profile } from '../../lib/api/auth';
	import { errorMessage as describeError } from '../../lib/api/client';
	import {
		getTeacherRatings,
		getTeacherRoster,
		getTeacherStats,
		listTeacherOfferings,
		updateTeacherGrade,
		type TeacherGradeStats,
		type TeacherOffering,
		type TeacherRatingSummary,
		type TeacherRosterEntry
	} from '../../lib/api/teacher';
	import { loadStaffSession, redirectOnAuthFailure } from '../../lib/staff/session';
	import ScoreBandsChart from '../../lib/components/ScoreBandsChart.svelte';
	import StaffShell from '../../lib/components/StaffShell.svelte';

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let offerings = $state<TeacherOffering[]>([]);
	let selectedTid = $state('');
	let selectedOid = $state<number | null>(null);
	let roster = $state<TeacherRosterEntry[]>([]);
	let rosterSortField = $state<'score' | 'sid' | 'name'>('score');
	let rosterSortDirection = $state<'asc' | 'desc'>('desc');
	let onlyFailing = $state(false);
	let stats = $state<TeacherGradeStats | null>(null);
	let ratings = $state<TeacherRatingSummary | null>(null);
	let detailLoading = $state(false);
	let detailError = $state('');
	let notice = $state('');
	let error = $state('');
	let gradeDialogOpen = $state(false);
	let rosterSearch = $state('');
	let savingSid = $state('');
	let scoreDrafts = $state<Record<string, string>>({});
	let reasonDrafts = $state<Record<string, string>>({});

	const termOptions = $derived.by(() => {
		const map = new Map<string, { tid: string; current: boolean }>();
		for (const offering of offerings) {
			const existing = map.get(offering.tid);
			if (existing) existing.current = existing.current || offering.is_current;
			else map.set(offering.tid, { tid: offering.tid, current: offering.is_current });
		}
		return [...map.values()].sort(
			(a, b) => Number(b.current) - Number(a.current) || b.tid.localeCompare(a.tid)
		);
	});
	const visibleOfferings = $derived(
		selectedTid ? offerings.filter((offering) => offering.tid === selectedTid) : []
	);
	const selectedOffering = $derived(
		visibleOfferings.find((offering) => offering.oid === selectedOid) ?? null
	);
	const normalizedRosterSearch = $derived(rosterSearch.trim().toLowerCase());
	const filteredRoster = $derived(
		normalizedRosterSearch
			? roster.filter((entry) => {
					const sid = entry.sid.toLowerCase();
					const name = entry.full_name.toLowerCase();
					const cohort = entry.cid.toLowerCase();
					return (
						sid.includes(normalizedRosterSearch) ||
						name.includes(normalizedRosterSearch) ||
						cohort.includes(normalizedRosterSearch)
					);
				})
			: roster
	);
	const displayedRoster = $derived.by(() => {
		const entries = onlyFailing
			? roster.filter((entry) => entry.score !== null && entry.score < 60)
			: [...roster];
		const direction = rosterSortDirection === 'asc' ? 1 : -1;
		return entries.sort((a, b) => {
			if (rosterSortField === 'score') {
				if (a.score === null || b.score === null) {
					if (a.score === null && b.score === null) return a.sid.localeCompare(b.sid);
					return a.score === null ? 1 : -1;
				}
				const diff = (a.score - b.score) * direction;
				return diff !== 0 ? diff : a.sid.localeCompare(b.sid);
			}
			if (rosterSortField === 'sid') {
				const diff = a.sid.localeCompare(b.sid, undefined, { numeric: true });
				return diff !== 0 ? diff * direction : a.full_name.localeCompare(b.full_name, 'zh-CN');
			}
			const diff = a.full_name.localeCompare(b.full_name, 'zh-CN');
			return diff !== 0 ? diff * direction : a.sid.localeCompare(b.sid);
		});
	});
	const gradeWindowClosed = $derived(
		selectedOffering ? Date.now() > new Date(selectedOffering.deadline).getTime() : false
	);
	const gradeBands = $derived(
		stats
			? [
					{ label: '90+', count: stats.b90 },
					{ label: '80–89', count: stats.b80 },
					{ label: '70–79', count: stats.b70 },
					{ label: '60–69', count: stats.b60 },
					{ label: '60 以下', count: stats.fail_n }
				]
			: []
	);

	onMount(() => {
		void boot();
	});

	async function boot() {
		bootError = '';
		booting = true;

		try {
			const session = await loadStaffSession('TEA');
			if (!session) return;
			user = session.user;
			token = session.token;
			offerings = await listTeacherOfferings(token);
			const currentTid = offerings.find((offering) => offering.is_current)?.tid ?? '';
			selectedTid = currentTid;
			const initialOffering = currentTid
				? offerings.find((offering) => offering.tid === currentTid)
				: null;
			if (initialOffering) {
				selectedOid = initialOffering.oid;
				await loadOffering(initialOffering.oid);
			}
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载教师工作台，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	async function loadOffering(oid: number) {
		gradeDialogOpen = false;
		rosterSearch = '';
		rosterSortField = 'score';
		rosterSortDirection = 'desc';
		onlyFailing = false;
		notice = '';
		error = '';
		detailError = '';
		detailLoading = true;

		try {
			const [rosterData, statsData, ratingData] = await Promise.all([
				getTeacherRoster(token, oid),
				getTeacherStats(token, oid),
				getTeacherRatings(token, oid)
			]);
			roster = rosterData;
			stats = statsData;
			ratings = ratingData;
			scoreDrafts = Object.fromEntries(
				rosterData.map((entry) => [entry.sid, entry.score === null ? '' : String(entry.score)])
			);
			reasonDrafts = Object.fromEntries(rosterData.map((entry) => [entry.sid, '']));
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			detailError = describeError(cause, '无法加载教学班数据，请稍后重试。');
		} finally {
			detailLoading = false;
		}
	}

	async function handleOfferingChange() {
		if (selectedOid === null) return;
		await loadOffering(selectedOid);
	}

	function clearOffering() {
		gradeDialogOpen = false;
		notice = '';
		error = '';
		detailError = '';
		detailLoading = false;
		selectedOid = null;
		roster = [];
		stats = null;
		ratings = null;
	}

	function handleTermChange() {
		const list = offerings.filter((offering) => offering.tid === selectedTid);
		if (list.some((offering) => offering.oid === selectedOid)) return;
		const first = list[0] ?? null;
		if (first) {
			selectedOid = first.oid;
			void loadOffering(first.oid);
		} else {
			clearOffering();
		}
	}

	function openGradeDialog() {
		if (gradeWindowClosed || roster.length === 0) return;
		rosterSearch = '';
		error = '';
		notice = '';
		scoreDrafts = Object.fromEntries(
			roster.map((entry) => [entry.sid, entry.score === null ? '' : String(entry.score)])
		);
		reasonDrafts = Object.fromEntries(roster.map((entry) => [entry.sid, '']));
		gradeDialogOpen = true;
	}

	function closeGradeDialog() {
		gradeDialogOpen = false;
		error = '';
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape' && gradeDialogOpen) closeGradeDialog();
	}

	async function saveGrade(entry: TeacherRosterEntry) {
		if (!selectedOffering || savingSid) return;
		const raw = (scoreDrafts[entry.sid] ?? '').trim();
		const score = Number(raw);
		if (
			raw === '' ||
			!/^\d+(\.\d{1,2})?$/.test(raw) ||
			!Number.isFinite(score) ||
			score < 0 ||
			score > 100
		) {
			error = '成绩必须是 0–100 之间的数字，最多保留两位小数。';
			return;
		}

		const reason = (reasonDrafts[entry.sid] ?? '').trim();
		if (entry.score !== null && score !== entry.score && reason === '') {
			error = '修改已有成绩必须填写原因。';
			return;
		}

		notice = '';
		error = '';
		savingSid = entry.sid;
		try {
			const updated = await updateTeacherGrade(token, selectedOffering.oid, entry.sid, {
				score,
				...(reason ? { reason } : {})
			});
			roster = roster.map((item) => (item.sid === entry.sid ? updated : item));
			scoreDrafts = {
				...scoreDrafts,
				[entry.sid]: updated.score === null ? '' : String(updated.score)
			};
			reasonDrafts = { ...reasonDrafts, [entry.sid]: '' };
			notice = `已保存 ${updated.full_name} 的成绩。`;
			stats = await getTeacherStats(token, selectedOffering.oid);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '成绩保存失败，请稍后重试。');
		} finally {
			savingSid = '';
		}
	}

	function displayScore(score: number | null): string {
		return score === null ? '待录入' : String(score);
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<svelte:head>
	<title>教师工作台 · SCS Student Course System</title>
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载教师工作台…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
				Teacher workspace
			</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载教师工作台</h1>
			<p role="alert" class="mt-3 text-sm leading-6 text-danger">{bootError}</p>
			<button
				type="button"
				onclick={() => void boot()}
				class="mt-6 inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
			>
				重试
			</button>
		</div>
	</main>
{:else if user}
	<StaffShell {user} active="teacher">
		<header>
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Teaching</p>
			<h1 class="mt-2 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
				教师工作台
			</h1>
		</header>

		<section
			class="mt-6 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
		>
			<div class="flex flex-wrap items-end justify-between gap-3">
				<div>
					<h2 class="text-base font-semibold text-foreground">我的教学班</h2>
					<p class="mt-1 text-xs text-muted">默认显示当前学期，可切换学期查看教学班。</p>
				</div>
				<div class="flex flex-wrap items-end gap-4">
					{#if termOptions.length > 0}
						<label class="flex items-center gap-2 text-xs text-muted">
							学期
							<select
								aria-label="选择学期"
								bind:value={selectedTid}
								onchange={handleTermChange}
								class="h-10 min-w-36 rounded-xl border border-line/70 bg-midnight px-3 text-sm text-foreground focus:border-accent/50 focus:outline-none"
							>
								{#if !termOptions.some((term) => term.current)}
									<option value="">请选择学期</option>
								{/if}
								{#each termOptions as term (term.tid)}
									<option value={term.tid}>
										{term.tid}{term.current ? '（当前学期）' : ''}
									</option>
								{/each}
							</select>
						</label>
					{/if}
					<label class="flex items-center gap-2 text-xs text-muted">
						教学班
						<select
							aria-label="选择教学班"
							bind:value={selectedOid}
							disabled={visibleOfferings.length === 0}
							onchange={() => void handleOfferingChange()}
							class="h-10 min-w-64 rounded-xl border border-line/70 bg-midnight px-3 text-sm text-foreground focus:border-accent/50 focus:outline-none disabled:opacity-50"
						>
							{#each visibleOfferings as offering (offering.oid)}
								<option value={offering.oid}>
									{offering.tid} · {offering.code} · {offering.title} · {offering.section_no} 班
								</option>
							{/each}
						</select>
					</label>
				</div>
			</div>

			{#if offerings.length === 0}
				<p
					class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
				>
					当前没有承担教学班。
				</p>
			{:else if !selectedTid}
				<p
					class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
				>
					当前没有进行中的学期，请选择学期查看教学班。
				</p>
			{:else if visibleOfferings.length === 0}
				<p
					class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
				>
					该学期没有教学班。
				</p>
			{:else if selectedOffering}
				<div class="mt-5 grid gap-3 text-sm sm:grid-cols-2 lg:grid-cols-4">
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">课程</p>
						<p class="mt-1 font-medium text-foreground">{selectedOffering.title}</p>
					</div>
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">教学班</p>
						<p class="mt-1 font-medium text-foreground">
							{selectedOffering.tid} · {selectedOffering.section_no} 班
						</p>
					</div>
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">人数 / 容量</p>
						<p class="mt-1 font-medium text-foreground">
							{selectedOffering.taken} / {selectedOffering.capacity}
						</p>
					</div>
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">成绩截止</p>
						<p class="mt-1 font-medium text-foreground">
							{selectedOffering.deadline.replace('T', ' ')}
						</p>
					</div>
				</div>
			{/if}
		</section>

		{#if !gradeDialogOpen}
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
		{/if}
		{#if detailError}
			<div
				role="alert"
				class="mt-5 rounded-2xl border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger"
			>
				{detailError}
			</div>
		{/if}

		{#if selectedOid !== null && detailLoading}
			<p class="mt-6 text-sm text-muted">正在加载教学班数据…</p>
		{:else if selectedOid !== null && selectedOffering}
			{#if stats}
				<section class="mt-6">
					<div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
						<article class="rounded-2xl border border-line/70 bg-surface p-5">
							<p class="text-xs text-muted">已出成绩</p>
							<p class="mt-3 text-2xl font-semibold text-foreground">{stats.graded} 人</p>
						</article>
						<article class="rounded-2xl border border-line/70 bg-surface p-5">
							<p class="text-xs text-muted">平均分</p>
							<p class="mt-3 text-2xl font-semibold text-foreground">
								{stats.mean_score === null ? '—' : stats.mean_score.toFixed(1)}
							</p>
						</article>
						<article class="rounded-2xl border border-line/70 bg-surface p-5">
							<p class="text-xs text-muted">最高分 / 最低分</p>
							<p class="mt-3 text-2xl font-semibold text-foreground">
								{stats.highest === null ? '—' : stats.highest} / {stats.lowest === null
									? '—'
									: stats.lowest}
							</p>
						</article>
						<article class="rounded-2xl border border-line/70 bg-surface p-5">
							<p class="text-xs text-muted">及格率</p>
							<p class="mt-3 text-2xl font-semibold text-foreground">
								{stats.pass_pct === null ? '—' : `${stats.pass_pct.toFixed(1)}%`}
							</p>
						</article>
					</div>

					<div class="mt-4">
						<ScoreBandsChart
							bands={gradeBands}
							title="成绩分布（90+ / 80–89 / 70–79 / 60–69 / 60 以下）"
						/>
					</div>
				</section>
			{/if}

			<section
				class="mt-6 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
			>
				<div class="flex flex-wrap items-center justify-between gap-3">
					<div>
						<h2 class="text-base font-semibold text-foreground">学生名单与成绩</h2>
						<p class="mt-1 text-xs text-muted">查看学生名单和当前成绩。</p>
					</div>
					<div class="flex flex-wrap items-center gap-2">
						{#if gradeWindowClosed}
							<span
								class="rounded-full border border-danger/30 bg-danger/10 px-3 py-1 text-[11px] text-danger"
							>
								已截止录分
							</span>
						{/if}
						<button
							type="button"
							disabled={roster.length === 0 || gradeWindowClosed}
							onclick={openGradeDialog}
							class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
						>
							修改成绩
						</button>
					</div>
				</div>

				{#if roster.length === 0}
					<p
						class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
					>
						当前教学班还没有选课学生。
					</p>
				{:else}
					<div class="mt-4 flex flex-wrap items-end gap-3">
						<label class="flex items-center gap-2 text-xs text-muted">
							排序
							<select
								aria-label="排序方式"
								bind:value={rosterSortField}
								class="h-9 min-w-28 rounded-xl border border-line/70 bg-midnight px-3 text-xs text-foreground focus:border-accent/50 focus:outline-none"
							>
								<option value="score">成绩</option>
								<option value="sid">学号</option>
								<option value="name">姓名</option>
							</select>
						</label>
						<button
							type="button"
							onclick={() =>
								(rosterSortDirection = rosterSortDirection === 'desc' ? 'asc' : 'desc')}
							aria-label={rosterSortDirection === 'desc' ? '切换为升序' : '切换为降序'}
							class="inline-flex h-9 items-center justify-center rounded-xl border border-line/70 px-3 text-xs font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
						>
							{rosterSortDirection === 'desc' ? '降序 ↓' : '升序 ↑'}
						</button>
						<label class="flex h-9 items-center gap-2 text-xs text-muted">
							<input
								type="checkbox"
								bind:checked={onlyFailing}
								class="h-4 w-4 rounded border-line/70 bg-midnight accent-accent"
							/>
							只查看不及格
						</label>
						<span class="ml-auto text-[11px] text-muted">
							显示 {displayedRoster.length} / {roster.length} 人
						</span>
					</div>

					{#if displayedRoster.length === 0}
						<p
							class="mt-4 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							没有符合条件的学生。
						</p>
					{:else}
						<ul class="mt-4 space-y-3" aria-label="学生名单">
							{#each displayedRoster as entry (entry.sid)}
								<li class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
									<div class="flex flex-wrap items-start justify-between gap-3">
										<div class="min-w-0 flex-1">
											<p class="text-sm font-medium text-foreground">{entry.full_name}</p>
											<p class="mt-1 text-xs text-muted">
												<span class="font-mono">{entry.sid}</span> · 行政班 {entry.cid}
											</p>
										</div>
										<span
											class="rounded-full border px-2.5 py-1 text-[11px] {entry.score === null
												? 'border-line/70 bg-midnight/40 text-muted'
												: 'border-success/30 bg-success/10 text-success'}"
										>
											{displayScore(entry.score)}
										</span>
									</div>
								</li>
							{/each}
						</ul>
					{/if}
				{/if}
			</section>

			<section
				class="mt-6 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
			>
				<h2 class="text-base font-semibold text-foreground">课程评价统计</h2>
				<p class="mt-1 text-xs text-muted">学生评价只展示聚合结果。</p>
				<div class="mt-4 grid gap-4 sm:grid-cols-2">
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">评价人数</p>
						<p class="mt-2 text-2xl font-semibold text-foreground">{ratings?.votes ?? 0}</p>
					</div>
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">平均星级</p>
						<p class="mt-2 text-2xl font-semibold text-foreground">
							{ratings?.mean_stars === null || ratings?.mean_stars === undefined
								? '—'
								: `${ratings.mean_stars.toFixed(1)} / 5`}
						</p>
					</div>
				</div>
				{#if !ratings || ratings.votes === 0}
					<p class="mt-4 text-xs text-muted">暂无课程评价。</p>
				{/if}
			</section>

			{#if gradeDialogOpen}
				<div
					class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
					role="presentation"
				>
					<div
						role="dialog"
						aria-modal="true"
						aria-labelledby="grade-dialog-title"
						class="max-h-[90vh] w-full max-w-2xl overflow-y-auto rounded-3xl border border-line bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
					>
						<div class="flex flex-wrap items-start justify-between gap-3">
							<div>
								<h2 id="grade-dialog-title" class="text-lg font-semibold text-foreground">
									修改成绩
								</h2>
								<p class="mt-1 text-xs text-muted">
									{selectedOffering.title} · {selectedOffering.tid} · {selectedOffering.section_no} 班
								</p>
							</div>
							<button
								type="button"
								onclick={closeGradeDialog}
								class="rounded-lg border border-line/70 px-3 py-1.5 text-xs font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
							>
								关闭
							</button>
						</div>

						<p class="mt-4 text-xs leading-5 text-muted">
							首次录入不需要原因；修改已有成绩必须填写原因。录分截止时间：{selectedOffering.deadline.replace(
								'T',
								' '
							)}
						</p>

						{#if notice}
							<div
								role="status"
								class="mt-4 rounded-2xl border border-success/30 bg-success/10 px-4 py-3 text-sm text-success"
							>
								{notice}
							</div>
						{/if}
						{#if error}
							<div
								role="alert"
								class="mt-4 rounded-2xl border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger"
							>
								{error}
							</div>
						{/if}

						<div class="mt-4 flex flex-wrap items-end gap-3">
							<label class="min-w-56 flex-1 text-[11px] text-muted">
								搜索学生
								<input
									type="search"
									aria-label="搜索学生"
									bind:value={rosterSearch}
									placeholder="输入姓名、学号或行政班"
									class="mt-1 block h-10 w-full rounded-xl border border-line/70 bg-midnight px-3 text-sm text-foreground placeholder:text-muted/50 focus:border-accent/50 focus:outline-none"
								/>
							</label>
							<span class="pb-2 text-[11px] text-muted">
								显示 {filteredRoster.length} / {roster.length} 人
							</span>
						</div>

						{#if filteredRoster.length === 0}
							<p
								class="mt-4 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
							>
								没有找到匹配的学生。
							</p>
						{:else}
							<ul class="mt-4 space-y-3">
								{#each filteredRoster as entry (entry.sid)}
									<li class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
										<div class="flex flex-wrap items-start justify-between gap-3">
											<div class="min-w-0 flex-1">
												<p class="text-sm font-medium text-foreground">{entry.full_name}</p>
												<p class="mt-1 text-xs text-muted">
													<span class="font-mono">{entry.sid}</span> · 行政班 {entry.cid}
												</p>
											</div>
											<span
												class="rounded-full border border-line/70 bg-midnight/40 px-2.5 py-1 text-[11px] text-muted"
											>
												当前 {displayScore(entry.score)}
											</span>
										</div>

										<div class="mt-4 flex flex-wrap items-end gap-3">
											<label class="text-[11px] text-muted">
												成绩
												<input
													type="number"
													min="0"
													max="100"
													step="0.01"
													inputmode="decimal"
													aria-label={`${entry.full_name} 成绩`}
													value={scoreDrafts[entry.sid] ?? ''}
													oninput={(event) => (scoreDrafts[entry.sid] = event.currentTarget.value)}
													disabled={savingSid !== ''}
													placeholder="0–100"
													class="mt-1 block h-10 w-28 rounded-xl border border-line/70 bg-midnight px-3 text-sm text-foreground focus:border-accent/50 focus:outline-none disabled:opacity-50"
												/>
											</label>
											<label class="min-w-56 flex-1 text-[11px] text-muted">
												改分原因（修改已有成绩时必填）
												<input
													type="text"
													maxlength="200"
													aria-label={`${entry.full_name} 改分原因`}
													bind:value={reasonDrafts[entry.sid]}
													disabled={savingSid !== ''}
													placeholder="例如：卷面合分复核"
													class="mt-1 block h-10 w-full rounded-xl border border-line/70 bg-midnight px-3 text-sm text-foreground placeholder:text-muted/50 focus:border-accent/50 focus:outline-none disabled:opacity-50"
												/>
											</label>
											<button
												type="button"
												disabled={savingSid !== ''}
												aria-label={`保存 ${entry.full_name} 的成绩`}
												onclick={() => void saveGrade(entry)}
												class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
											>
												{savingSid === entry.sid
													? '保存中…'
													: entry.score === null
														? '录入成绩'
														: '保存成绩'}
											</button>
										</div>
									</li>
								{/each}
							</ul>
						{/if}
					</div>
				</div>
			{/if}
		{/if}
	</StaffShell>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="text-sm">正在跳转…</p>
	</main>
{/if}
