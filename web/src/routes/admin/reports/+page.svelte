<script lang="ts">
	import { onMount } from 'svelte';
	import type { Profile } from '../../../lib/api/auth';
	import {
		listChoices,
		listGradeChanges,
		listRatingReport,
		listRoomUsage,
		listSaturation,
		listTerms,
		listWorkload,
		type ChoiceReportRow,
		type GradeChange,
		type RatingReportRow,
		type RoomUsageReportRow,
		type SaturationReportRow,
		type Term,
		type WorkloadReportRow
	} from '../../../lib/api/admin';
	import { currentTermFor, orderTermsForSelect } from '../../../lib/admin/terms';
	import { errorMessage as describeError } from '../../../lib/api/client';
	import { downloadCsv } from '../../../lib/export';
	import { loadStaffSession, redirectOnAuthFailure } from '../../../lib/staff/session';
	import StaffShell from '../../../lib/components/StaffShell.svelte';
	import {
		choicesCsv,
		clampFillPct,
		EMPTY_GRADE_FILTERS,
		formatFillPct,
		formatNumber,
		formatStars,
		formatTimestamp,
		gradeChangesCsv,
		parseGradeFilters,
		ratingsCsv,
		roomUsageCsv,
		saturationCsv,
		workloadCsv,
		type CsvTable,
		type GradeChangeFilters
	} from './report-utils';

	const tabs = [
		{ key: 'choices', label: '学生选课明细' },
		{ key: 'saturation', label: '课程饱和度' },
		{ key: 'workload', label: '教师工作量' },
		{ key: 'room-usage', label: '教室占用' },
		{ key: 'ratings', label: '评价统计' },
		{ key: 'grade-changes', label: '改分日志' }
	] as const;

	type TabKey = (typeof tabs)[number]['key'];
	type ReportKey = Exclude<TabKey, 'grade-changes'>;

	function emptyFlags(): Record<TabKey, boolean> {
		return {
			choices: false,
			saturation: false,
			workload: false,
			'room-usage': false,
			ratings: false,
			'grade-changes': false
		};
	}

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let activeTab = $state<TabKey>('choices');

	let terms = $state<Term[]>([]);
	let currentTid = $state<string | null>(null);
	let selectedTid = $state('');
	let choices = $state<ChoiceReportRow[]>([]);
	let saturation = $state<SaturationReportRow[]>([]);
	let workload = $state<WorkloadReportRow[]>([]);
	let roomUsage = $state<RoomUsageReportRow[]>([]);
	let ratings = $state<RatingReportRow[]>([]);
	let gradeChanges = $state<GradeChange[]>([]);

	let loaded = $state<Record<TabKey, boolean>>(emptyFlags());
	let loading = $state<Record<TabKey, boolean>>(emptyFlags());
	let tabErrors = $state<Record<TabKey, string>>({
		choices: '',
		saturation: '',
		workload: '',
		'room-usage': '',
		ratings: '',
		'grade-changes': ''
	});

	let sidInput = $state('');
	let oidInput = $state('');
	let gradeFilterError = $state('');
	let gradeFilters = $state<GradeChangeFilters>({ ...EMPTY_GRADE_FILTERS });
	let gradeRequestSeq = 0;

	const orderedTerms = $derived(orderTermsForSelect(terms, currentTid));
	const visibleChoices = $derived(
		selectedTid ? choices.filter((row) => row.tid === selectedTid) : []
	);
	const visibleSaturation = $derived(
		selectedTid ? saturation.filter((row) => row.tid === selectedTid) : []
	);
	const visibleWorkload = $derived(
		selectedTid ? workload.filter((row) => row.tid === selectedTid) : []
	);
	const visibleRoomUsage = $derived(
		selectedTid ? roomUsage.filter((row) => row.tid === selectedTid) : []
	);
	const visibleRatings = $derived(
		selectedTid ? ratings.filter((row) => row.tid === selectedTid) : []
	);
	const visibleGradeChanges = $derived(
		selectedTid ? gradeChanges.filter((row) => row.tid === selectedTid) : []
	);

	const hasGradeFilters = $derived(gradeFilters.sid !== '' || gradeFilters.oid !== null);
	const gradeFilterSummary = $derived(
		[
			gradeFilters.sid ? `学号 ${gradeFilters.sid}` : '',
			gradeFilters.oid !== null ? `教学班 ${gradeFilters.oid}` : ''
		]
			.filter(Boolean)
			.join('，')
	);

	onMount(() => {
		void boot();
	});

	async function boot() {
		bootError = '';
		booting = true;

		try {
			const session = await loadStaffSession('ADM');
			if (!session) return;
			user = session.user;
			token = session.token;
			const termData = await listTerms(token);
			terms = termData;
			currentTid = currentTermFor(termData)?.tid ?? null;
			selectedTid = currentTid ?? orderTermsForSelect(termData, null)[0]?.tid ?? '';
			await loadReport('choices');
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载报表中心，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	async function loadReport(key: ReportKey) {
		if (loading[key]) return;
		loading = { ...loading, [key]: true };
		tabErrors = { ...tabErrors, [key]: '' };

		try {
			if (key === 'choices') choices = await listChoices(token);
			else if (key === 'saturation') saturation = await listSaturation(token);
			else if (key === 'workload') workload = await listWorkload(token);
			else if (key === 'room-usage') roomUsage = await listRoomUsage(token);
			else ratings = await listRatingReport(token);
			loaded = { ...loaded, [key]: true };
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			tabErrors = {
				...tabErrors,
				[key]: describeError(cause, '加载报表数据失败，请稍后重试。')
			};
			loaded = { ...loaded, [key]: false };
		} finally {
			loading = { ...loading, [key]: false };
		}
	}

	async function loadGradeChanges() {
		const seq = ++gradeRequestSeq;
		loading = { ...loading, 'grade-changes': true };
		tabErrors = { ...tabErrors, 'grade-changes': '' };

		const filters: { sid?: string; oid?: number } = {};
		if (gradeFilters.sid) filters.sid = gradeFilters.sid;
		if (gradeFilters.oid !== null) filters.oid = gradeFilters.oid;

		try {
			const rows = await listGradeChanges(token, filters);
			if (seq !== gradeRequestSeq) return;
			gradeChanges = rows;
			loaded = { ...loaded, 'grade-changes': true };
		} catch (cause) {
			if (seq !== gradeRequestSeq) return;
			if (await redirectOnAuthFailure(cause)) return;
			tabErrors = {
				...tabErrors,
				'grade-changes': describeError(cause, '加载改分日志失败，请稍后重试。')
			};
			loaded = { ...loaded, 'grade-changes': false };
		} finally {
			if (seq === gradeRequestSeq) loading = { ...loading, 'grade-changes': false };
		}
	}

	function selectTab(key: TabKey) {
		activeTab = key;
		if (key === 'grade-changes') {
			if (!loaded[key] && !loading[key]) void loadGradeChanges();
			return;
		}
		if (!loaded[key] && !loading[key]) void loadReport(key);
	}

	function retryTab(key: TabKey) {
		if (key === 'grade-changes') void loadGradeChanges();
		else void loadReport(key);
	}

	function handleTabKeydown(event: KeyboardEvent, index: number) {
		let nextIndex: number;
		if (event.key === 'ArrowRight') nextIndex = (index + 1) % tabs.length;
		else if (event.key === 'ArrowLeft') nextIndex = (index - 1 + tabs.length) % tabs.length;
		else if (event.key === 'Home') nextIndex = 0;
		else if (event.key === 'End') nextIndex = tabs.length - 1;
		else return;

		event.preventDefault();
		const next = tabs[nextIndex];
		selectTab(next.key);
		const tablist = (event.currentTarget as HTMLButtonElement | null)?.parentElement;
		tablist?.querySelectorAll<HTMLButtonElement>('[role="tab"]').item(nextIndex)?.focus();
	}

	function handleGradeFilterSubmit(event: SubmitEvent) {
		event.preventDefault();
		gradeFilterError = '';

		const parsed = parseGradeFilters({ sid: sidInput, oid: oidInput });
		if (!parsed.ok) {
			gradeFilterError = parsed.error;
			return;
		}

		gradeFilters = parsed.filters;
		sidInput = parsed.filters.sid;
		oidInput = parsed.filters.oid === null ? '' : String(parsed.filters.oid);
		void loadGradeChanges();
	}

	function clearGradeFilters() {
		gradeFilterError = '';
		sidInput = '';
		oidInput = '';
		gradeFilters = { ...EMPTY_GRADE_FILTERS };
		void loadGradeChanges();
	}

	function exportCsv(table: CsvTable) {
		downloadCsv(table.filename, table.headers, table.rows);
	}

	function canExport(key: TabKey): boolean {
		return loaded[key] && !loading[key] && !tabErrors[key];
	}

	function fillBarWidth(value: number): string {
		return `${clampFillPct(value)}%`;
	}

	function fillBarClass(value: number): string {
		if (value >= 100) return 'bg-danger';
		if (value >= 80) return 'bg-accent';
		return 'bg-success';
	}
</script>

<svelte:head>
	<title>报表中心 · SCS Student Course System</title>
	<meta
		name="description"
		content="管理员查看选课明细、课程饱和度、教师工作量、教室占用、评价统计和改分日志，并导出 CSV。"
	/>
</svelte:head>

{#snippet loadingState(message: string)}
	<p role="status" class="mt-5 flex items-center gap-2 py-6 text-sm text-muted">
		<span
			class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
			aria-hidden="true"
		></span>
		{message}
	</p>
{/snippet}

{#snippet errorState(message: string, key: TabKey)}
	<div class="mt-5 rounded-2xl border border-danger/30 bg-danger/10 p-4">
		<p role="alert" class="text-sm leading-6 text-danger">{message}</p>
		<button
			type="button"
			onclick={() => retryTab(key)}
			class="mt-3 inline-flex h-9 items-center justify-center rounded-lg border border-line bg-midnight/40 px-3 text-xs font-medium text-foreground transition-colors hover:border-accent/40 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
		>
			重试
		</button>
	</div>
{/snippet}

{#snippet emptyState(title: string, hint: string)}
	<div class="mt-5 rounded-2xl border border-dashed border-line/80 px-5 py-10 text-center">
		<p class="text-sm font-medium text-foreground">{title}</p>
		<p class="mt-1.5 text-xs leading-5 text-muted">{hint}</p>
	</div>
{/snippet}

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载报表中心…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Reporting</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载报表中心</h1>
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
	<StaffShell {user} active="reports">
		<header class="flex flex-wrap items-end justify-between gap-4">
			<div>
				<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Reporting</p>
				<h1 class="mt-2 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
					报表中心
				</h1>
			</div>
			{#if orderedTerms.length > 0}
				<label class="flex items-center gap-2 text-xs text-muted">
					学期
					<select
						aria-label="选择学期"
						bind:value={selectedTid}
						class="h-10 min-w-36 rounded-xl border border-line/70 bg-midnight px-3 text-sm text-foreground focus:border-accent/50 focus:outline-none"
					>
						{#each orderedTerms as term (term.tid)}
							<option value={term.tid}>
								{term.tid}{term.tid === currentTid ? '（当前学期）' : ''}
							</option>
						{/each}
					</select>
				</label>
			{/if}
		</header>

		<section
			class="mt-6 overflow-hidden rounded-3xl border border-line/70 bg-surface shadow-[var(--shadow-panel)]"
		>
			<div class="border-b border-line/60 bg-midnight/40 px-4 sm:px-6">
				<div class="flex flex-wrap gap-1" role="tablist" aria-label="报表类型">
					{#each tabs as tab, index (tab.key)}
						<button
							type="button"
							role="tab"
							id={`report-tab-${tab.key}`}
							aria-selected={activeTab === tab.key}
							aria-controls={activeTab === tab.key ? `report-panel-${tab.key}` : undefined}
							tabindex={activeTab === tab.key ? 0 : -1}
							onclick={() => selectTab(tab.key)}
							onkeydown={(event) => handleTabKeydown(event, index)}
							class="-mb-px rounded-t-lg border-b-2 px-3 py-2.5 text-sm font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none {activeTab ===
							tab.key
								? 'border-accent text-accent'
								: 'border-transparent text-muted hover:border-line hover:text-foreground'}"
						>
							{tab.label}
						</button>
					{/each}
				</div>
			</div>

			<div
				id={`report-panel-${activeTab}`}
				role="tabpanel"
				aria-labelledby={`report-tab-${activeTab}`}
				class="p-5 sm:p-6"
			>
				{#if activeTab === 'choices'}
					<div class="flex flex-wrap items-start justify-between gap-3">
						<div>
							<h2 class="text-lg font-semibold text-foreground">学生选课明细</h2>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							{#if loaded.choices && !loading.choices && !tabErrors.choices}
								<span class="text-xs text-muted">
									共 <span class="font-medium text-foreground">{visibleChoices.length}</span> 条
								</span>
							{/if}
							<button
								type="button"
								onclick={() => exportCsv(choicesCsv(visibleChoices))}
								disabled={!canExport('choices')}
								aria-label="导出学生选课明细 CSV"
								class="inline-flex h-9 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-3 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
							>
								导出 CSV
							</button>
						</div>
					</div>

					{#if loading.choices}
						{@render loadingState('正在加载学生选课明细…')}
					{:else if tabErrors.choices}
						{@render errorState(tabErrors.choices, 'choices')}
					{:else if visibleChoices.length === 0}
						{@render emptyState('暂无选课记录。', '学生完成选课后，选课明细会显示在这里。')}
					{:else}
						<div class="mt-4 max-h-[560px] overflow-auto rounded-2xl border border-line/60">
							<table class="w-full min-w-[900px] border-collapse text-left text-sm">
								<caption class="sr-only">
									学生选课明细，包含学号、姓名、行政班、学期、教学班、课程和选课时间
								</caption>
								<thead
									class="sticky top-0 z-10 bg-surface text-[11px] tracking-wide text-muted uppercase shadow-[0_1px_0_var(--color-line)]"
								>
									<tr>
										<th scope="col" class="px-4 py-3 font-medium">学号</th>
										<th scope="col" class="px-4 py-3 font-medium">姓名</th>
										<th scope="col" class="px-4 py-3 font-medium">行政班</th>
										<th scope="col" class="px-4 py-3 font-medium">学期</th>
										<th scope="col" class="px-4 py-3 font-medium">教学班编号</th>
										<th scope="col" class="px-4 py-3 font-medium">课程号</th>
										<th scope="col" class="px-4 py-3 font-medium">课程名称</th>
										<th scope="col" class="px-4 py-3 font-medium">选课时间</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleChoices as row (`${row.tid}-${row.oid}-${row.sid}`)}
										<tr
											class="border-t border-line/50 align-middle transition-colors hover:bg-midnight/30"
										>
											<td class="px-4 py-3 font-mono text-xs text-foreground">{row.sid}</td>
											<td class="px-4 py-3 text-foreground">{row.full_name}</td>
											<td class="px-4 py-3 text-muted">{row.cid}</td>
											<td class="px-4 py-3 text-muted">{row.tid}</td>
											<td class="px-4 py-3 font-mono text-xs text-foreground tabular-nums">
												{row.oid}
											</td>
											<td class="px-4 py-3 font-mono text-xs text-muted">{row.code}</td>
											<td class="px-4 py-3 text-foreground">{row.title}</td>
											<td class="px-4 py-3 whitespace-nowrap text-muted tabular-nums">
												{formatTimestamp(row.chosen_at)}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				{:else if activeTab === 'saturation'}
					<div class="flex flex-wrap items-start justify-between gap-3">
						<div>
							<h2 class="text-lg font-semibold text-foreground">课程饱和度</h2>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							{#if loaded.saturation && !loading.saturation && !tabErrors.saturation}
								<span class="text-xs text-muted">
									共 <span class="font-medium text-foreground">{visibleSaturation.length}</span> 条
								</span>
							{/if}
							<button
								type="button"
								onclick={() => exportCsv(saturationCsv(visibleSaturation))}
								disabled={!canExport('saturation')}
								aria-label="导出课程饱和度 CSV"
								class="inline-flex h-9 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-3 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
							>
								导出 CSV
							</button>
						</div>
					</div>

					{#if loading.saturation}
						{@render loadingState('正在加载课程饱和度…')}
					{:else if tabErrors.saturation}
						{@render errorState(tabErrors.saturation, 'saturation')}
					{:else if visibleSaturation.length === 0}
						{@render emptyState(
							'暂无教学班容量数据。',
							'创建教学班并开放选课后，这里会显示容量、已选人数与饱和度。'
						)}
					{:else}
						<div class="mt-4 max-h-[560px] overflow-auto rounded-2xl border border-line/60">
							<table class="w-full min-w-[1040px] border-collapse text-left text-sm">
								<caption class="sr-only">
									课程饱和度，包含学期、教学班、课程、教师、容量、已选、余量、填充率与截止时间
								</caption>
								<thead
									class="sticky top-0 z-10 bg-surface text-[11px] tracking-wide text-muted uppercase shadow-[0_1px_0_var(--color-line)]"
								>
									<tr>
										<th scope="col" class="px-4 py-3 font-medium">学期</th>
										<th scope="col" class="px-4 py-3 font-medium">教学班</th>
										<th scope="col" class="px-4 py-3 font-medium">课程</th>
										<th scope="col" class="px-4 py-3 font-medium">学分</th>
										<th scope="col" class="px-4 py-3 font-medium">教师</th>
										<th scope="col" class="px-4 py-3 font-medium">容量</th>
										<th scope="col" class="px-4 py-3 font-medium">已选</th>
										<th scope="col" class="px-4 py-3 font-medium">余量</th>
										<th scope="col" class="px-4 py-3 font-medium">饱和度</th>
										<th scope="col" class="px-4 py-3 font-medium">选课截止</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleSaturation as row (`${row.tid}-${row.oid}`)}
										<tr
											class="border-t border-line/50 align-middle transition-colors hover:bg-midnight/30"
										>
											<td class="px-4 py-3 text-muted">{row.tid}</td>
											<td class="px-4 py-3 whitespace-nowrap">
												<span class="font-mono text-xs text-foreground tabular-nums">
													{row.oid}
												</span>
												<span class="ml-1.5 text-[11px] text-muted">第 {row.section_no} 班</span>
											</td>
											<td class="px-4 py-3">
												<span class="block text-foreground">{row.title}</span>
												<span class="mt-0.5 block font-mono text-[11px] text-muted">
													{row.code}
												</span>
											</td>
											<td class="px-4 py-3 text-foreground tabular-nums">
												{formatNumber(row.credits)}
											</td>
											<td class="px-4 py-3 whitespace-nowrap">
												<span class="block text-foreground">{row.teacher_name}</span>
												<span class="mt-0.5 block font-mono text-[11px] text-muted">
													{row.teacher}
												</span>
											</td>
											<td class="px-4 py-3 text-foreground tabular-nums">{row.capacity}</td>
											<td class="px-4 py-3 text-foreground tabular-nums">{row.taken}</td>
											<td class="px-4 py-3 whitespace-nowrap">
												<span
													class="tabular-nums {row.free_seats <= 0
														? 'text-danger'
														: 'text-foreground'}"
												>
													{row.free_seats}
												</span>
												{#if row.free_seats <= 0}
													<span class="ml-1.5 text-[10px] font-medium text-danger/80"> 已满 </span>
												{/if}
											</td>
											<td class="px-4 py-3">
												<div class="flex min-w-[190px] items-center gap-2.5">
													<div
														role="progressbar"
														aria-label={`${row.title} 饱和度`}
														aria-valuemin="0"
														aria-valuemax="100"
														aria-valuenow={Math.round(clampFillPct(row.fill_pct))}
														aria-valuetext={formatFillPct(row.fill_pct)}
														class="h-2 flex-1 overflow-hidden rounded-full bg-midnight/80 ring-1 ring-line/70 ring-inset"
													>
														<div
															class="h-full rounded-full transition-[width] {fillBarClass(
																row.fill_pct
															)}"
															style:width={fillBarWidth(row.fill_pct)}
														></div>
													</div>
													<span
														class="w-14 shrink-0 text-right font-mono text-xs tabular-nums {row.fill_pct >=
														100
															? 'text-danger'
															: 'text-foreground'}"
													>
														{formatFillPct(row.fill_pct)}
													</span>
												</div>
											</td>
											<td class="px-4 py-3 whitespace-nowrap text-muted tabular-nums">
												{formatTimestamp(row.deadline)}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				{:else if activeTab === 'workload'}
					<div class="flex flex-wrap items-start justify-between gap-3">
						<div>
							<h2 class="text-lg font-semibold text-foreground">教师工作量</h2>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							{#if loaded.workload && !loading.workload && !tabErrors.workload}
								<span class="text-xs text-muted">
									共 <span class="font-medium text-foreground">{visibleWorkload.length}</span> 条
								</span>
							{/if}
							<button
								type="button"
								onclick={() => exportCsv(workloadCsv(visibleWorkload))}
								disabled={!canExport('workload')}
								aria-label="导出教师工作量 CSV"
								class="inline-flex h-9 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-3 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
							>
								导出 CSV
							</button>
						</div>
					</div>

					{#if loading.workload}
						{@render loadingState('正在加载教师工作量…')}
					{:else if tabErrors.workload}
						{@render errorState(tabErrors.workload, 'workload')}
					{:else if visibleWorkload.length === 0}
						{@render emptyState(
							'暂无教师工作量数据。',
							'教师承担教学班并完成排课后，这里会统计课程、教学班与节次。'
						)}
					{:else}
						<div class="mt-4 max-h-[560px] overflow-auto rounded-2xl border border-line/60">
							<table class="w-full min-w-[620px] border-collapse text-left text-sm">
								<caption class="sr-only">
									教师工作量，包含学期、教师、课程门数、教学班数和排课节次
								</caption>
								<thead
									class="sticky top-0 z-10 bg-surface text-[11px] tracking-wide text-muted uppercase shadow-[0_1px_0_var(--color-line)]"
								>
									<tr>
										<th scope="col" class="px-4 py-3 font-medium">学期</th>
										<th scope="col" class="px-4 py-3 font-medium">教师工号</th>
										<th scope="col" class="px-4 py-3 font-medium">教师姓名</th>
										<th scope="col" class="px-4 py-3 font-medium">课程门数</th>
										<th scope="col" class="px-4 py-3 font-medium">教学班数</th>
										<th scope="col" class="px-4 py-3 font-medium">排课节次</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleWorkload as row (`${row.tid}-${row.teacher}`)}
										<tr
											class="border-t border-line/50 align-middle transition-colors hover:bg-midnight/30"
										>
											<td class="px-4 py-3 text-muted">{row.tid}</td>
											<td class="px-4 py-3 font-mono text-xs text-foreground">{row.teacher}</td>
											<td class="px-4 py-3 text-foreground">{row.teacher_name}</td>
											<td class="px-4 py-3 text-foreground tabular-nums">{row.courses}</td>
											<td class="px-4 py-3 text-foreground tabular-nums">{row.sections}</td>
											<td
												class="px-4 py-3 tabular-nums {row.periods === 0
													? 'text-muted'
													: 'text-foreground'}"
											>
												{row.periods}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				{:else if activeTab === 'room-usage'}
					<div class="flex flex-wrap items-start justify-between gap-3">
						<div>
							<h2 class="text-lg font-semibold text-foreground">教室占用</h2>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							{#if loaded['room-usage'] && !loading['room-usage'] && !tabErrors['room-usage']}
								<span class="text-xs text-muted">
									共 <span class="font-medium text-foreground">{visibleRoomUsage.length}</span> 条
								</span>
							{/if}
							<button
								type="button"
								onclick={() => exportCsv(roomUsageCsv(visibleRoomUsage))}
								disabled={!canExport('room-usage')}
								aria-label="导出教室占用 CSV"
								class="inline-flex h-9 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-3 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
							>
								导出 CSV
							</button>
						</div>
					</div>

					{#if loading['room-usage']}
						{@render loadingState('正在加载教室占用…')}
					{:else if tabErrors['room-usage']}
						{@render errorState(tabErrors['room-usage'], 'room-usage')}
					{:else if visibleRoomUsage.length === 0}
						{@render emptyState(
							'暂无教室占用数据。',
							'教室排课完成后，这里会显示各教室的已排节次。'
						)}
					{:else}
						<div class="mt-4 max-h-[560px] overflow-auto rounded-2xl border border-line/60">
							<table class="w-full min-w-[440px] border-collapse text-left text-sm">
								<caption class="sr-only">教室占用，包含学期、教室和已排节次</caption>
								<thead
									class="sticky top-0 z-10 bg-surface text-[11px] tracking-wide text-muted uppercase shadow-[0_1px_0_var(--color-line)]"
								>
									<tr>
										<th scope="col" class="px-4 py-3 font-medium">学期</th>
										<th scope="col" class="px-4 py-3 font-medium">教室</th>
										<th scope="col" class="px-4 py-3 font-medium">已排节次</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleRoomUsage as row (`${row.tid}-${row.rid}`)}
										<tr
											class="border-t border-line/50 align-middle transition-colors hover:bg-midnight/30"
										>
											<td class="px-4 py-3 text-muted">{row.tid}</td>
											<td class="px-4 py-3 font-mono text-xs text-foreground">{row.rid}</td>
											<td
												class="px-4 py-3 tabular-nums {row.periods === 0
													? 'text-muted'
													: 'text-foreground'}"
											>
												{row.periods}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				{:else if activeTab === 'ratings'}
					<div class="flex flex-wrap items-start justify-between gap-3">
						<div>
							<h2 class="text-lg font-semibold text-foreground">评价统计</h2>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							{#if loaded.ratings && !loading.ratings && !tabErrors.ratings}
								<span class="text-xs text-muted">
									共 <span class="font-medium text-foreground">{visibleRatings.length}</span> 条
								</span>
							{/if}
							<button
								type="button"
								onclick={() => exportCsv(ratingsCsv(visibleRatings))}
								disabled={!canExport('ratings')}
								aria-label="导出评价统计 CSV"
								class="inline-flex h-9 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-3 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
							>
								导出 CSV
							</button>
						</div>
					</div>

					{#if loading.ratings}
						{@render loadingState('正在加载评价统计…')}
					{:else if tabErrors.ratings}
						{@render errorState(tabErrors.ratings, 'ratings')}
					{:else if visibleRatings.length === 0}
						{@render emptyState(
							'暂无课程评价统计。',
							'学生提交课程评价后，这里会汇总评价人数与平均星级。'
						)}
					{:else}
						<div class="mt-4 max-h-[560px] overflow-auto rounded-2xl border border-line/60">
							<table class="w-full min-w-[560px] border-collapse text-left text-sm">
								<caption class="sr-only">
									评价统计，包含学期、教学班、课程、评价人数和平均星级
								</caption>
								<thead
									class="sticky top-0 z-10 bg-surface text-[11px] tracking-wide text-muted uppercase shadow-[0_1px_0_var(--color-line)]"
								>
									<tr>
										<th scope="col" class="px-4 py-3 font-medium">学期</th>
										<th scope="col" class="px-4 py-3 font-medium">教学班编号</th>
										<th scope="col" class="px-4 py-3 font-medium">课程号</th>
										<th scope="col" class="px-4 py-3 font-medium">评价人数</th>
										<th scope="col" class="px-4 py-3 font-medium">平均星级</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleRatings as row (`${row.tid}-${row.oid}`)}
										<tr
											class="border-t border-line/50 align-middle transition-colors hover:bg-midnight/30"
										>
											<td class="px-4 py-3 text-muted">{row.tid}</td>
											<td class="px-4 py-3 font-mono text-xs text-foreground tabular-nums">
												{row.oid}
											</td>
											<td class="px-4 py-3 font-mono text-xs text-muted">{row.code}</td>
											<td
												class="px-4 py-3 tabular-nums {row.votes === 0
													? 'text-muted'
													: 'text-foreground'}"
											>
												{row.votes}
											</td>
											<td class="px-4 py-3 tabular-nums">
												{#if row.mean_stars === null}
													<span class="text-muted">—</span>
												{:else}
													<span class="font-medium text-accent">
														{formatStars(row.mean_stars)}
													</span>
												{/if}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				{:else if activeTab === 'grade-changes'}
					<div class="flex flex-wrap items-start justify-between gap-3">
						<div>
							<h2 class="text-lg font-semibold text-foreground">改分日志</h2>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							{#if loaded['grade-changes'] && !loading['grade-changes'] && !tabErrors['grade-changes']}
								<span class="text-xs text-muted">
									共 <span class="font-medium text-foreground">{visibleGradeChanges.length}</span>
									条{#if hasGradeFilters}（{gradeFilterSummary}）{/if}
								</span>
							{/if}
							<button
								type="button"
								onclick={() => exportCsv(gradeChangesCsv(visibleGradeChanges, gradeFilters))}
								disabled={!canExport('grade-changes')}
								aria-label="导出改分日志 CSV"
								class="inline-flex h-9 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-3 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
							>
								导出 CSV
							</button>
						</div>
					</div>

					<form
						class="mt-4 grid gap-3 rounded-2xl border border-line/70 bg-midnight/30 p-3.5 sm:grid-cols-[minmax(150px,200px)_minmax(150px,200px)_auto] sm:items-end"
						role="search"
						aria-label="筛选改分日志"
						novalidate
						onsubmit={handleGradeFilterSubmit}
					>
						<div>
							<label for="grade-sid" class="mb-1 block text-[11px] font-medium text-muted">
								学号
							</label>
							<input
								id="grade-sid"
								name="sid"
								type="text"
								bind:value={sidInput}
								autocomplete="off"
								autocapitalize="none"
								spellcheck="false"
								placeholder="例如 2507（可留空）"
								class="h-10 w-full rounded-lg border border-line bg-midnight px-3 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none"
							/>
						</div>
						<div>
							<label for="grade-oid" class="mb-1 block text-[11px] font-medium text-muted">
								教学班编号
							</label>
							<input
								id="grade-oid"
								name="oid"
								type="text"
								inputmode="numeric"
								bind:value={oidInput}
								autocomplete="off"
								placeholder="例如 101（可留空）"
								class="h-10 w-full rounded-lg border border-line bg-midnight px-3 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none"
							/>
						</div>
						<div class="flex items-center gap-2">
							<button
								type="submit"
								class="inline-flex h-10 items-center justify-center rounded-lg bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
							>
								查询
							</button>
							<button
								type="button"
								onclick={clearGradeFilters}
								class="inline-flex h-10 items-center justify-center rounded-lg border border-line px-3 text-sm font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
							>
								清空
							</button>
						</div>
					</form>
					<p class="mt-2 text-[11px] leading-5 text-muted">
						两项均可留空；同时填写时按“学号 +
						教学班”组合筛选。学号仅支持字母、数字、下划线和短横线。
					</p>
					{#if gradeFilterError}
						<p role="alert" class="mt-2 text-xs leading-5 text-danger">{gradeFilterError}</p>
					{/if}

					{#if loading['grade-changes']}
						{@render loadingState('正在加载改分日志…')}
					{:else if tabErrors['grade-changes']}
						{@render errorState(tabErrors['grade-changes'], 'grade-changes')}
					{:else if visibleGradeChanges.length === 0}
						{#if hasGradeFilters}
							<div
								class="mt-5 rounded-2xl border border-dashed border-line/80 px-5 py-10 text-center"
							>
								<p class="text-sm font-medium text-foreground">没有符合筛选条件的改分记录。</p>
								<p class="mt-1.5 text-xs leading-5 text-muted">
									当前筛选：{gradeFilterSummary}。请调整条件或清空筛选。
								</p>
								<button
									type="button"
									onclick={clearGradeFilters}
									class="mt-4 inline-flex h-9 items-center justify-center rounded-lg border border-line/70 px-3 text-xs font-medium text-foreground transition-colors hover:border-accent/40 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
								>
									清空筛选条件
								</button>
							</div>
						{:else}
							{@render emptyState(
								'暂无改分日志。',
								'只有修改已有成绩时才会生成改分日志，首次录入不会记录。'
							)}
						{/if}
					{:else}
						<div class="mt-4 max-h-[560px] overflow-auto rounded-2xl border border-line/60">
							<table class="w-full min-w-[960px] border-collapse text-left text-sm">
								<caption class="sr-only">
									改分日志，包含日志编号、学号、教学班、操作人、改分时间、原成绩、新成绩和原因
								</caption>
								<thead
									class="sticky top-0 z-10 bg-surface text-[11px] tracking-wide text-muted uppercase shadow-[0_1px_0_var(--color-line)]"
								>
									<tr>
										<th scope="col" class="px-4 py-3 font-medium">日志编号</th>
										<th scope="col" class="px-4 py-3 font-medium">学号</th>
										<th scope="col" class="px-4 py-3 font-medium">教学班编号</th>
										<th scope="col" class="px-4 py-3 font-medium">操作人</th>
										<th scope="col" class="px-4 py-3 font-medium">改分时间</th>
										<th scope="col" class="px-4 py-3 font-medium">原成绩</th>
										<th scope="col" class="px-4 py-3 font-medium">新成绩</th>
										<th scope="col" class="px-4 py-3 font-medium">改分原因</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleGradeChanges as row (row.log_id)}
										<tr
											class="border-t border-line/50 align-middle transition-colors hover:bg-midnight/30"
										>
											<td class="px-4 py-3 font-mono text-xs text-muted tabular-nums">
												{row.log_id}
											</td>
											<td class="px-4 py-3 font-mono text-xs text-foreground">{row.sid}</td>
											<td class="px-4 py-3 font-mono text-xs text-foreground tabular-nums">
												{row.oid}
											</td>
											<td class="px-4 py-3 font-mono text-xs text-muted">{row.editor}</td>
											<td class="px-4 py-3 whitespace-nowrap text-muted tabular-nums">
												{formatTimestamp(row.changed_at)}
											</td>
											<td class="px-4 py-3 text-muted tabular-nums">
												{formatNumber(row.old_score)}
											</td>
											<td class="px-4 py-3 font-medium text-accent tabular-nums">
												{formatNumber(row.new_score)}
											</td>
											<td class="px-4 py-3 text-foreground">{row.reason}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				{/if}
			</div>
		</section>
	</StaffShell>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="text-sm">正在跳转…</p>
	</main>
{/if}
