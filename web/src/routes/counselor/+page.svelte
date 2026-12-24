<script lang="ts">
	import { onMount } from 'svelte';
	import type { Profile } from '../../lib/api/auth';
	import { errorMessage as describeError } from '../../lib/api/client';
	import {
		getCounselorClassStats,
		getCounselorCurrentTerm,
		getCounselorFocus,
		getCounselorRanking,
		getCounselorScholars,
		getCounselorStudentGrades,
		getCounselorTermStats,
		getCounselorTopCourses,
		getCounselorWarnings,
		listCounselorClasses,
		listCounselorStudents,
		type CounselorClass,
		type CounselorClassStat,
		type CounselorCurrentTerm,
		type CounselorRankedStudent,
		type CounselorStudent,
		type CounselorStudentGrade,
		type CounselorTermStat,
		type CounselorTopCourse
	} from '../../lib/api/counselor';
	import { downloadCsv } from '../../lib/export';
	import { loadStaffSession, redirectOnAuthFailure } from '../../lib/staff/session';
	import StaffShell from '../../lib/components/StaffShell.svelte';

	const tabs = [
		{ key: 'overview', label: '总览' },
		{ key: 'students', label: '学生与成绩' },
		{ key: 'stats', label: '班级统计' },
		{ key: 'warnings', label: '学业预警' },
		{ key: 'ranking', label: '排名与奖学金' },
		{ key: 'courses', label: '课程分析' }
	] as const;

	type Section = (typeof tabs)[number]['key'];

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let classes = $state<CounselorClass[]>([]);
	let currentTerm = $state<CounselorCurrentTerm | null>(null);
	let selectedTid = $state('');
	let selectedCid = $state('');
	let students = $state<CounselorStudent[]>([]);
	let classStats = $state<CounselorClassStat[]>([]);
	let termStats = $state<CounselorTermStat[]>([]);
	let warnings = $state<CounselorTermStat[]>([]);
	let focus = $state<CounselorTermStat[]>([]);
	let topCourses = $state<CounselorTopCourse[]>([]);
	let ranking = $state<CounselorRankedStudent[]>([]);
	let scholars = $state<CounselorRankedStudent[]>([]);
	let scholarLimit = $state(3);
	let detailLoading = $state(false);
	let detailError = $state('');
	let section = $state<Section>('overview');
	let selectedStudent = $state<CounselorStudent | null>(null);
	let studentGrades = $state<CounselorStudentGrade[]>([]);
	let gradesLoading = $state(false);
	let gradesError = $state('');

	const selectedClass = $derived(classes.find((item) => item.cid === selectedCid) ?? null);
	const currentTid = $derived(currentTerm?.tid ?? null);
	const isCurrentTermSelected = $derived(currentTid !== null && selectedTid === currentTid);
	const termOptions = $derived.by(() => {
		const tids = new Set<string>();
		if (currentTid) tids.add(currentTid);
		for (const rows of [
			classStats,
			termStats,
			warnings,
			focus,
			topCourses,
			ranking,
			scholars,
			studentGrades
		]) {
			for (const row of rows) tids.add(row.tid);
		}
		return [...tids]
			.sort((a, b) => Number(b === currentTid) - Number(a === currentTid) || b.localeCompare(a))
			.map((tid) => ({ tid, current: tid === currentTid }));
	});
	const visibleClassStats = $derived(
		selectedTid ? classStats.filter((row) => row.tid === selectedTid) : []
	);
	const visibleTermStats = $derived(
		selectedTid ? termStats.filter((row) => row.tid === selectedTid) : []
	);
	const visibleWarnings = $derived(
		selectedTid ? warnings.filter((row) => row.tid === selectedTid) : []
	);
	const visibleFocus = $derived(selectedTid ? focus.filter((row) => row.tid === selectedTid) : []);
	const visibleTopCourses = $derived(
		selectedTid ? topCourses.filter((row) => row.tid === selectedTid) : []
	);
	const visibleRanking = $derived(
		selectedTid ? ranking.filter((row) => row.tid === selectedTid) : []
	);
	const visibleScholars = $derived(
		selectedTid ? scholars.filter((row) => row.tid === selectedTid) : []
	);
	const visibleStudentGrades = $derived(
		selectedTid ? studentGrades.filter((row) => row.tid === selectedTid) : []
	);
	const overallStats = $derived(visibleClassStats.at(-1) ?? null);
	const limitedScholars = $derived(
		visibleScholars.filter((row) => row.pos <= Math.max(1, scholarLimit))
	);

	onMount(() => {
		void boot();
	});

	async function boot() {
		bootError = '';
		booting = true;

		try {
			const session = await loadStaffSession('ADV');
			if (!session) return;
			user = session.user;
			token = session.token;
			const [classData, currentTermData] = await Promise.all([
				listCounselorClasses(token),
				getCounselorCurrentTerm(token)
			]);
			classes = classData;
			currentTerm = currentTermData;
			selectedTid = currentTermData?.tid ?? '';
			if (classes.length > 0) {
				selectedCid = classes[0].cid;
				await loadClass(classes[0].cid);
			}
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载辅导员工作台，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	async function loadClass(cid: string) {
		detailError = '';
		detailLoading = true;
		selectedStudent = null;
		studentGrades = [];
		gradesError = '';
		section = 'overview';

		try {
			const [
				studentData,
				classStatData,
				termStatData,
				warningData,
				focusData,
				topData,
				rankingData,
				scholarData
			] = await Promise.all([
				listCounselorStudents(token, cid),
				getCounselorClassStats(token, cid),
				getCounselorTermStats(token, cid),
				getCounselorWarnings(token, cid),
				getCounselorFocus(token, cid),
				getCounselorTopCourses(token, cid),
				getCounselorRanking(token, cid),
				getCounselorScholars(token, cid)
			]);
			students = studentData;
			classStats = classStatData;
			termStats = termStatData;
			warnings = warningData;
			focus = focusData;
			topCourses = topData;
			ranking = rankingData;
			scholars = scholarData;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			detailError = describeError(cause, '无法加载班级数据，请稍后重试。');
		} finally {
			detailLoading = false;
		}
	}

	async function handleClassChange() {
		if (!selectedCid) return;
		await loadClass(selectedCid);
	}

	async function selectStudent(student: CounselorStudent) {
		selectedStudent = student;
		studentGrades = [];
		gradesError = '';
		gradesLoading = true;

		try {
			studentGrades = await getCounselorStudentGrades(token, student.sid);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			gradesError = describeError(cause, '无法加载学生成绩。');
		} finally {
			gradesLoading = false;
		}
	}

	function scoreLabel(score: number | null): string {
		return score === null ? '待录入' : score.toFixed(2);
	}

	function numberLabel(value: number | null, suffix = ''): string {
		return value === null ? '—' : `${value.toFixed(1)}${suffix}`;
	}

	function exportTermStats(filename: string, rows: CounselorTermStat[]) {
		downloadCsv(
			filename,
			['学期', '学号', '姓名', '选课门数', '已出分门数', '平均分', '不及格门数'],
			rows.map((row) => [
				row.tid,
				row.sid,
				row.full_name,
				row.selected_n,
				row.graded,
				row.mean_score ?? '',
				row.fail_n
			])
		);
	}

	function exportRanking(filename: string, rows: CounselorRankedStudent[]) {
		downloadCsv(
			filename,
			['学期', '学号', '姓名', '平均分', '不及格门数', '名次'],
			rows.map((row) => [
				row.tid,
				row.sid,
				row.full_name,
				row.mean_score ?? '',
				row.fail_n,
				row.pos
			])
		);
	}

	function exportTopCourses() {
		downloadCsv(
			`class-${selectedCid}-top-courses.csv`,
			['学期', '课程号', '课程名', '不及格人数', '名次'],
			visibleTopCourses.map((row) => [row.tid, row.code, row.title, row.fail_students, row.pos])
		);
	}
</script>

<svelte:head>
	<title>辅导员工作台 · SCS Student Course System</title>
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载辅导员工作台…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
				Counselor workspace
			</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载辅导员工作台</h1>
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
	<StaffShell {user} active="counselor">
		<header>
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Counseling</p>
			<h1 class="mt-2 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
				辅导员工作台
			</h1>
			<p class="mt-3 max-w-2xl text-sm leading-6 text-muted sm:text-[15px]">
				跟踪所带行政班学生的选课与成绩，查看班级统计、学业预警、课程排名和奖学金候选名单。
			</p>
		</header>

		<section
			class="mt-6 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
		>
			<div class="flex flex-wrap items-end justify-between gap-3">
				<div>
					<h2 class="text-base font-semibold text-foreground">我的班级</h2>
					<p class="mt-1 text-xs text-muted">
						学生名单包含班级内所有在籍学生，未选课学生也会显示。
					</p>
					<p class="mt-1 text-xs text-muted">
						{currentTerm
							? `默认显示当前学期（${currentTerm.tid}）数据，可切换学期查看。`
							: '当前没有进行中的学期，可切换学期查看。'}
					</p>
				</div>
				<div class="flex flex-wrap items-end gap-4">
					<label class="flex items-center gap-2 text-xs text-muted">
						行政班
						<select
							aria-label="选择行政班"
							bind:value={selectedCid}
							disabled={classes.length === 0}
							onchange={() => void handleClassChange()}
							class="h-10 min-w-56 rounded-xl border border-line/70 bg-midnight px-3 text-sm text-foreground focus:border-accent/50 focus:outline-none disabled:opacity-50"
						>
							{#each classes as item (item.cid)}
								<option value={item.cid}>{item.cid} · {item.cname}（{item.students} 人）</option>
							{/each}
						</select>
					</label>
					{#if termOptions.length > 0}
						<label class="flex items-center gap-2 text-xs text-muted">
							学期
							<select
								aria-label="选择学期"
								bind:value={selectedTid}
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
				</div>
			</div>

			{#if classes.length === 0}
				<p
					class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
				>
					当前没有所带行政班。
				</p>
			{:else if selectedClass}
				<div class="mt-5 grid gap-3 text-sm sm:grid-cols-2 lg:grid-cols-4">
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">行政班</p>
						<p class="mt-1 font-medium text-foreground">{selectedClass.cname}</p>
					</div>
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">在籍学生</p>
						<p class="mt-1 font-medium text-foreground">{selectedClass.students} 人</p>
					</div>
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">
							{isCurrentTermSelected ? '当前学期平均分 / 及格率' : '所选学期平均分 / 及格率'}
						</p>
						<p class="mt-1 font-medium text-foreground">
							{numberLabel(overallStats?.mean_score ?? null)} / {numberLabel(
								overallStats?.pass_pct ?? null,
								'%'
							)}
						</p>
					</div>
					<div class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
						<p class="text-xs text-muted">预警 / 重点学生</p>
						<p class="mt-1 font-medium text-foreground">
							{visibleWarnings.length} / {visibleFocus.length} 条
						</p>
					</div>
				</div>
			{/if}
		</section>

		{#if detailError}
			<div
				role="alert"
				class="mt-5 rounded-2xl border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger"
			>
				{detailError}
			</div>
		{/if}

		{#if selectedCid && detailLoading}
			<p class="mt-6 text-sm text-muted">正在加载班级数据…</p>
		{:else if selectedCid}
			<div class="mt-6 flex flex-wrap gap-2" role="tablist" aria-label="辅导员页面">
				{#each tabs as tab (tab.key)}
					<button
						type="button"
						role="tab"
						aria-selected={section === tab.key}
						onclick={() => (section = tab.key)}
						class="rounded-xl border px-3.5 py-2 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none {section ===
						tab.key
							? 'border-accent/40 bg-accent/15 text-accent'
							: 'border-line/70 bg-surface text-muted hover:text-foreground'}"
					>
						{tab.label}
					</button>
				{/each}
			</div>

			{#if section === 'overview'}
				<section class="mt-5 grid gap-4 lg:grid-cols-2">
					<div class="rounded-3xl border border-line/70 bg-surface p-5">
						<h2 class="text-base font-semibold text-foreground">分学期班级成绩</h2>
						{#if visibleClassStats.length === 0}
							<p class="mt-4 text-sm text-muted">
								{isCurrentTermSelected ? '当前学期暂无班级成绩。' : '该学期暂无班级成绩。'}
							</p>
						{:else}
							<div class="mt-4 overflow-x-auto">
								<table class="w-full text-left text-xs">
									<thead class="text-muted">
										<tr>
											<th class="pr-4 pb-2 font-medium">学期</th><th class="pr-4 pb-2 font-medium">
												已出分
											</th><th class="pr-4 pb-2 font-medium">平均分</th><th
												class="pr-4 pb-2 font-medium"
											>
												及格率
											</th>
										</tr>
									</thead>
									<tbody>
										{#each visibleClassStats as stat (stat.tid)}
											<tr class="border-t border-line/50">
												<td class="py-2 pr-4 text-foreground">{stat.tid}</td>
												<td class="py-2 pr-4 text-foreground">{stat.graded}</td>
												<td class="py-2 pr-4 text-foreground">{numberLabel(stat.mean_score)}</td>
												<td class="py-2 pr-4 text-foreground">{numberLabel(stat.pass_pct, '%')}</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
					<div class="rounded-3xl border border-line/70 bg-surface p-5">
						<h2 class="text-base font-semibold text-foreground">挂科重点学生</h2>
						<p class="mt-1 text-xs text-muted">不及格课程数达到 2 门及以上。</p>
						{#if visibleFocus.length === 0}
							<p class="mt-4 text-sm text-muted">
								{isCurrentTermSelected ? '当前学期暂无重点学生。' : '该学期暂无重点学生。'}
							</p>
						{:else}
							<ul class="mt-4 space-y-2">
								{#each visibleFocus as row (`${row.tid}-${row.sid}`)}
									<li
										class="flex items-center justify-between gap-3 rounded-xl border border-danger/20 bg-danger/5 px-3 py-2 text-xs"
									>
										<span class="text-foreground">
											{row.full_name} <span class="font-mono text-muted">{row.sid}</span>
										</span>
										<span class="text-danger">{row.tid} · 不及格 {row.fail_n} 门</span>
									</li>
								{/each}
							</ul>
						{/if}
					</div>
				</section>
			{:else if section === 'students'}
				<section
					class="mt-5 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)]"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<div>
							<h2 class="text-base font-semibold text-foreground">学生名单</h2>
							<p class="mt-1 text-xs text-muted">共 {students.length} 人，包含未选课学生。</p>
						</div>
					</div>
					{#if students.length === 0}
						<p class="mt-4 text-sm text-muted">该班级暂无学生。</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[520px] text-left text-sm">
								<thead class="text-xs text-muted">
									<tr>
										<th class="pr-4 pb-2 font-medium">学号</th><th class="pr-4 pb-2 font-medium">
											姓名
										</th><th class="pr-4 pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each students as student (student.sid)}
										<tr class="border-t border-line/50">
											<td class="py-2.5 pr-4 font-mono text-xs text-foreground">{student.sid}</td>
											<td class="py-2.5 pr-4 text-foreground">{student.full_name}</td>
											<td class="py-2.5">
												<button
													type="button"
													onclick={() => void selectStudent(student)}
													aria-label={`查看 ${student.full_name} 的成绩`}
													class="rounded-lg border border-accent/30 bg-accent/10 px-3 py-1.5 text-xs font-medium text-accent transition-colors hover:bg-accent/15 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
												>
													查看成绩
												</button>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}

					{#if selectedStudent}
						<div class="mt-5 rounded-2xl border border-line/60 bg-midnight/30 p-4">
							<div class="flex flex-wrap items-center justify-between gap-3">
								<h3 class="text-sm font-semibold text-foreground">
									{selectedStudent.full_name} 的成绩
									<span class="ml-1 font-mono text-xs font-normal text-muted">
										{selectedStudent.sid}
									</span>
								</h3>
								<button
									type="button"
									onclick={() => {
										selectedStudent = null;
										studentGrades = [];
									}}
									class="text-xs text-muted hover:text-foreground"
								>
									收起
								</button>
							</div>
							{#if gradesLoading}
								<p class="mt-3 text-xs text-muted">正在加载成绩…</p>
							{:else if gradesError}
								<p role="alert" class="mt-3 text-xs text-danger">{gradesError}</p>
							{:else if visibleStudentGrades.length === 0}
								<p class="mt-3 text-xs text-muted">
									{isCurrentTermSelected
										? '该学生当前学期暂无选课和成绩记录。'
										: '该学生所选学期暂无选课和成绩记录。'}
								</p>
							{:else}
								<ul class="mt-4 space-y-2">
									{#each visibleStudentGrades as grade (`${grade.tid}-${grade.oid}`)}
										<li
											class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-line/50 bg-surface px-3 py-2 text-xs"
										>
											<span class="text-foreground">
												{grade.tid} · {grade.title}（{grade.code}）
											</span>
											<span class="flex items-center gap-2">
												<span class="text-muted">{scoreLabel(grade.score)}</span>
												<span
													class="rounded-full border px-2 py-0.5 {grade.result_flag === '不及格'
														? 'border-danger/30 bg-danger/10 text-danger'
														: grade.result_flag === '及格'
															? 'border-success/30 bg-success/10 text-success'
															: 'border-line/60 text-muted'}"
												>
													{grade.result_flag}
												</span>
											</span>
										</li>
									{/each}
								</ul>
							{/if}
						</div>
					{/if}
				</section>
			{:else if section === 'stats'}
				<section
					class="mt-5 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)]"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<div>
							<h2 class="text-base font-semibold text-foreground">学生学期统计</h2>
							<p class="mt-1 text-xs text-muted">
								{isCurrentTermSelected
									? '当前学期每个学生的选课、出分、平均分和不及格门数。'
									: '所选学期每个学生的选课、出分、平均分和不及格门数。'}
							</p>
						</div>
						<button
							type="button"
							onclick={() =>
								exportTermStats(`class-${selectedCid}-term-stats.csv`, visibleTermStats)}
							class="rounded-lg border border-line/70 px-3 py-2 text-xs text-muted hover:text-foreground"
						>
							导出 CSV
						</button>
					</div>
					{#if visibleTermStats.length === 0}
						<p class="mt-4 text-sm text-muted">
							{isCurrentTermSelected ? '当前学期暂无学期成绩统计。' : '该学期暂无学期成绩统计。'}
						</p>
					{:else}
						<div class="mt-4 max-h-[460px] overflow-auto">
							<table class="w-full min-w-[720px] text-left text-xs">
								<thead class="sticky top-0 bg-surface text-muted">
									<tr>
										<th class="pr-3 pb-2 font-medium">学期</th><th class="pr-3 pb-2 font-medium">
											学号
										</th><th class="pr-3 pb-2 font-medium">姓名</th><th
											class="pr-3 pb-2 font-medium"
										>
											选课
										</th><th class="pr-3 pb-2 font-medium">已出分</th><th
											class="pr-3 pb-2 font-medium"
										>
											平均分
										</th><th class="pr-3 pb-2 font-medium">不及格</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleTermStats as row (`${row.tid}-${row.sid}`)}
										<tr class="border-t border-line/50">
											<td class="py-2 pr-3 text-foreground">{row.tid}</td>
											<td class="py-2 pr-3 font-mono text-foreground">{row.sid}</td>
											<td class="py-2 pr-3 text-foreground">{row.full_name}</td>
											<td class="py-2 pr-3 text-foreground">{row.selected_n}</td>
											<td class="py-2 pr-3 text-foreground">{row.graded}</td>
											<td class="py-2 pr-3 text-foreground">{numberLabel(row.mean_score)}</td>
											<td class="py-2 pr-3 {row.fail_n > 0 ? 'text-danger' : 'text-foreground'}">
												{row.fail_n}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			{:else if section === 'warnings'}
				<section class="mt-5 space-y-4">
					<div class="rounded-3xl border border-danger/30 bg-danger/5 p-5">
						<div class="flex flex-wrap items-center justify-between gap-3">
							<div>
								<h2 class="text-base font-semibold text-foreground">学业预警名单</h2>
								<p class="mt-1 text-xs text-muted">不及格课程数大于 0 的学生。</p>
							</div>
							<button
								type="button"
								onclick={() =>
									exportTermStats(`class-${selectedCid}-warnings.csv`, visibleWarnings)}
								aria-label="导出学业预警名单"
								class="rounded-lg border border-line/70 px-3 py-2 text-xs text-muted hover:text-foreground"
							>
								导出预警名单
							</button>
						</div>
						{#if visibleWarnings.length === 0}
							<p class="mt-4 text-sm text-muted">
								{isCurrentTermSelected ? '当前学期暂无学业预警学生。' : '该学期暂无学业预警学生。'}
							</p>
						{:else}
							<div class="mt-4 overflow-x-auto">
								<table class="w-full min-w-[560px] text-left text-xs">
									<thead class="text-muted">
										<tr>
											<th class="pr-3 pb-2 font-medium">学期</th><th class="pr-3 pb-2 font-medium">
												学号
											</th><th class="pr-3 pb-2 font-medium">姓名</th><th
												class="pr-3 pb-2 font-medium"
											>
												平均分
											</th><th class="pr-3 pb-2 font-medium">不及格门数</th>
										</tr>
									</thead>
									<tbody>
										{#each visibleWarnings as row (`${row.tid}-${row.sid}`)}
											<tr class="border-t border-line/50">
												<td class="py-2 pr-3 text-foreground">{row.tid}</td>
												<td class="py-2 pr-3 font-mono text-foreground">{row.sid}</td>
												<td class="py-2 pr-3 text-foreground">{row.full_name}</td>
												<td class="py-2 pr-3 text-foreground">{numberLabel(row.mean_score)}</td>
												<td class="py-2 pr-3 text-danger">{row.fail_n}</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>

					<div class="rounded-3xl border border-line/70 bg-surface p-5">
						<h2 class="text-base font-semibold text-foreground">重点学生</h2>
						<p class="mt-1 text-xs text-muted">不及格课程数达到两门及以上。</p>
						{#if visibleFocus.length === 0}
							<p class="mt-4 text-sm text-muted">
								{isCurrentTermSelected ? '当前学期暂无重点学生。' : '该学期暂无重点学生。'}
							</p>
						{:else}
							<div class="mt-4 overflow-x-auto">
								<table class="w-full min-w-[560px] text-left text-xs">
									<thead class="text-muted">
										<tr>
											<th class="pr-3 pb-2 font-medium">学期</th><th class="pr-3 pb-2 font-medium">
												学号
											</th><th class="pr-3 pb-2 font-medium">姓名</th><th
												class="pr-3 pb-2 font-medium"
											>
												平均分
											</th><th class="pr-3 pb-2 font-medium">不及格门数</th>
										</tr>
									</thead>
									<tbody>
										{#each visibleFocus as row (`${row.tid}-${row.sid}`)}
											<tr class="border-t border-line/50">
												<td class="py-2 pr-3 text-foreground">{row.tid}</td>
												<td class="py-2 pr-3 font-mono text-foreground">{row.sid}</td>
												<td class="py-2 pr-3 text-foreground">{row.full_name}</td>
												<td class="py-2 pr-3 text-foreground">{numberLabel(row.mean_score)}</td>
												<td class="py-2 pr-3 text-danger">{row.fail_n}</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
				</section>
			{:else if section === 'ranking'}
				<section class="mt-5 grid gap-4 xl:grid-cols-2">
					<div class="rounded-3xl border border-line/70 bg-surface p-5">
						<div class="flex flex-wrap items-center justify-between gap-3">
							<div>
								<h2 class="text-base font-semibold text-foreground">班级排名</h2>
								<p class="mt-1 text-xs text-muted">按平均分降序排名；只统计全部已出分的学生。</p>
							</div>
							<button
								type="button"
								onclick={() => exportRanking(`class-${selectedCid}-ranking.csv`, visibleRanking)}
								aria-label="导出班级排名"
								class="rounded-lg border border-line/70 px-3 py-2 text-xs text-muted hover:text-foreground"
							>
								导出排名
							</button>
						</div>
						{#if visibleRanking.length === 0}
							<p class="mt-4 text-sm text-muted">
								{isCurrentTermSelected ? '当前学期暂无排名数据。' : '该学期暂无排名数据。'}
							</p>
						{:else}
							<div class="mt-4 max-h-[420px] overflow-auto">
								<table class="w-full min-w-[480px] text-left text-xs">
									<thead class="sticky top-0 bg-surface text-muted">
										<tr>
											<th class="pr-3 pb-2 font-medium">学期</th><th class="pr-3 pb-2 font-medium">
												名次
											</th><th class="pr-3 pb-2 font-medium">学号</th><th
												class="pr-3 pb-2 font-medium"
											>
												姓名
											</th><th class="pr-3 pb-2 font-medium">平均分</th>
										</tr>
									</thead>
									<tbody>
										{#each visibleRanking as row (`${row.tid}-${row.sid}`)}
											<tr class="border-t border-line/50">
												<td class="py-2 pr-3 text-foreground">{row.tid}</td>
												<td class="py-2 pr-3 text-foreground">{row.pos}</td>
												<td class="py-2 pr-3 font-mono text-foreground">{row.sid}</td>
												<td class="py-2 pr-3 text-foreground">{row.full_name}</td>
												<td class="py-2 pr-3 text-foreground">{numberLabel(row.mean_score)}</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
					<div class="rounded-3xl border border-line/70 bg-surface p-5">
						<div class="flex flex-wrap items-center justify-between gap-3">
							<div>
								<h2 class="text-base font-semibold text-foreground">奖学金候选名单</h2>
								<p class="mt-1 text-xs text-muted">
									平均分排名前 N 且无不及格课程的学生，每学期分别取前 N 名。
								</p>
							</div>
							<div class="flex flex-wrap items-end gap-2">
								<label class="text-[11px] text-muted">
									每学期名额 N
									<input
										type="number"
										min="1"
										max="50"
										aria-label="奖学金每学期名额"
										bind:value={scholarLimit}
										class="ml-2 h-9 w-20 rounded-lg border border-line/70 bg-midnight px-2 text-xs text-foreground focus:border-accent/50 focus:outline-none"
									/>
								</label>
								<button
									type="button"
									onclick={() =>
										exportRanking(`class-${selectedCid}-scholars.csv`, limitedScholars)}
									aria-label="导出奖学金候选名单"
									class="rounded-lg border border-line/70 px-3 py-2 text-xs text-muted hover:text-foreground"
								>
									导出候选名单
								</button>
							</div>
						</div>
						{#if limitedScholars.length === 0}
							<p class="mt-4 text-sm text-muted">
								{isCurrentTermSelected
									? '当前学期暂无奖学金候选学生。'
									: '该学期暂无奖学金候选学生。'}
							</p>
						{:else}
							<ol class="mt-4 space-y-2">
								{#each limitedScholars as row (`${row.tid}-${row.sid}`)}
									<li
										class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-line/50 bg-midnight/20 px-3 py-2 text-xs"
									>
										<span class="text-foreground">
											{row.tid} · {row.pos} 名 · {row.full_name}
											<span class="font-mono text-muted">{row.sid}</span>
										</span>
										<span class="text-success">{numberLabel(row.mean_score)} 分</span>
									</li>
								{/each}
							</ol>
						{/if}
					</div>
				</section>
			{:else if section === 'courses'}
				<section
					class="mt-5 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)]"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<div>
							<h2 class="text-base font-semibold text-foreground">不及格人数最多的课程</h2>
							<p class="mt-1 text-xs text-muted">按学期列出不及格人数最多的前五门课程。</p>
						</div>
						<button
							type="button"
							onclick={exportTopCourses}
							class="rounded-lg border border-line/70 px-3 py-2 text-xs text-muted hover:text-foreground"
						>
							导出 CSV
						</button>
					</div>
					{#if visibleTopCourses.length === 0}
						<p class="mt-4 text-sm text-muted">
							{isCurrentTermSelected
								? '当前学期暂无不及格课程数据。'
								: '该学期暂无不及格课程数据。'}
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[520px] text-left text-xs">
								<thead class="text-muted">
									<tr>
										<th class="pr-3 pb-2 font-medium">学期</th><th class="pr-3 pb-2 font-medium">
											名次
										</th><th class="pr-3 pb-2 font-medium">课程号</th><th
											class="pr-3 pb-2 font-medium"
										>
											课程名
										</th><th class="pr-3 pb-2 font-medium">不及格人数</th>
									</tr>
								</thead>
								<tbody>
									{#each visibleTopCourses as row (`${row.tid}-${row.code}`)}
										<tr class="border-t border-line/50">
											<td class="py-2 pr-3 text-foreground">{row.tid}</td>
											<td class="py-2 pr-3 text-foreground">{row.pos}</td>
											<td class="py-2 pr-3 font-mono text-foreground">{row.code}</td>
											<td class="py-2 pr-3 text-foreground">{row.title}</td>
											<td class="py-2 pr-3 text-danger">{row.fail_students}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			{/if}
		{/if}
	</StaffShell>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="text-sm">正在跳转…</p>
	</main>
{/if}
