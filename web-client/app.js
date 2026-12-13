let concepts = [];
let currentConcept = null;
let recommendedConceptId = 102;
let simulatedElapsedSec = 60;

async function initApp() {
    const [metricsRes, conceptsRes] = await Promise.all([
        fetch('/api/metrics'),
        fetch('/api/concepts')
    ]);
    const metrics = await metricsRes.json();
    const vocab = await conceptsRes.json();
    concepts = vocab.concepts || [];

    document.getElementById('statusBadge').textContent = 'Engine Aktif (Real-Time Adaptive)';

    if (metrics.history && metrics.history.length > 0) {
        const last = metrics.history[metrics.history.length - 1];
        document.getElementById('kpiRows').textContent = last.total_rows.toLocaleString('id-ID');
        document.getElementById('kpiLoss').textContent = last.loss.toFixed(4);
        document.getElementById('kpiAcc').textContent = last.accuracy.toFixed(1) + '%';
        document.getElementById('kpiGraph').textContent = `${last.graph_nodes} Node / ${last.graph_edges} Edge`;
        drawLearningChart(metrics.history);
    }

    const slider = document.getElementById('diffSlider');
    const diffVal = document.getElementById('diffVal');
    const renderHawkes = () => {
        const d = parseFloat(slider.value);
        diffVal.textContent = d.toFixed(2);
        drawHawkesChart(metrics.hawkes_base_decay || 0.015, metrics.hawkes_difficulty_sens || 0.04, d);
    };
    slider.addEventListener('input', renderHawkes);
    renderHawkes();

    renderTopicChips();
    setupTimeButtons();

    document.getElementById('btnNextConcept').addEventListener('click', () => {
        loadConceptById(recommendedConceptId);
    });

    if (concepts.length > 0) {
        loadConceptById(concepts[0].id);
    }
}

function renderTopicChips() {
    const wrap = document.getElementById('topicChips');
    wrap.innerHTML = '';
    concepts.forEach(c => {
        const btn = document.createElement('button');
        btn.className = 'chip-btn';
        btn.textContent = `${c.domain.split(' ')[0]}: ${c.title}`;
        btn.onclick = () => loadConceptById(c.id);
        wrap.appendChild(btn);
    });
}

function setupTimeButtons() {
    document.querySelectorAll('.time-buttons .btn-ghost').forEach(btn => {
        btn.addEventListener('click', () => {
            document.querySelectorAll('.time-buttons .btn-ghost').forEach(b => b.classList.remove('active'));
            btn.classList.add('active');
            simulatedElapsedSec = parseFloat(btn.dataset.sec);
            if (currentConcept) {
                sendInteraction(1.0, true);
            }
        });
    });
}

function loadConceptById(id) {
    const found = concepts.find(c => c.id === id) || concepts[0];
    if (!found) return;
    currentConcept = found;

    document.getElementById('conceptDomain').textContent = found.domain;
    document.getElementById('conceptDiff').textContent = `Tingkat Kesulitan: ${(found.difficulty * 100).toFixed(0)}%`;
    document.getElementById('conceptTitle').textContent = found.title;
    document.getElementById('conceptSummary').textContent = found.summary;
    document.getElementById('conceptQuestion').textContent = found.question;

    const fb = document.getElementById('feedbackBanner');
    fb.className = 'feedback-banner hidden';

    const optWrap = document.getElementById('optionsContainer');
    optWrap.innerHTML = '';
    found.options.forEach((optText, idx) => {
        const btn = document.createElement('button');
        btn.className = 'option-btn';
        btn.textContent = optText;
        btn.onclick = () => handleAnswer(idx, btn);
        optWrap.appendChild(btn);
    });

    sendInteraction(1.0, true);
}

async function handleAnswer(selectedIdx, clickedBtn) {
    const isCorrect = selectedIdx === currentConcept.answer_index;
    document.querySelectorAll('.option-btn').forEach((b, idx) => {
        b.disabled = true;
        if (idx === currentConcept.answer_index) b.classList.add('correct');
        else if (b === clickedBtn && !isCorrect) b.classList.add('wrong');
    });

    const fb = document.getElementById('feedbackBanner');
    fb.className = isCorrect ? 'feedback-banner ok' : 'feedback-banner err';
    fb.textContent = isCorrect
        ? 'Tepat! NCM mencatat penguasaan Anda meningkat dan menyiapkan materi berikutnya.'
        : 'Kurang tepat. NCM menurunkan tingkat kesulitan sementara agar konsep ini kuat terlebih dahulu.';

    await sendInteraction(isCorrect ? 1.0 : 0.0, false);
}

async function sendInteraction(isCorrectVal, silentPreview) {
    if (!currentConcept) return;
    const res = await fetch('/api/interact', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
            user_id: 101,
            concept_id: currentConcept.id,
            is_correct: isCorrectVal,
            elapsed_seconds: simulatedElapsedSec,
            difficulty: currentConcept.difficulty
        })
    });
    const data = await res.json();

    const masteryPct = Math.round(data.current_mastery * 100);
    const retentionPct = Math.round(data.current_retention * 100);

    document.getElementById('userMasteryVal').textContent = masteryPct + '%';
    document.getElementById('userMasteryFill').style.width = masteryPct + '%';
    document.getElementById('userRetentionVal').textContent = retentionPct + '%';
    document.getElementById('userRetentionFill').style.width = retentionPct + '%';

    const rec = data.recommendation;
    recommendedConceptId = rec.recommended_concept_id;
    const nextObj = concepts.find(c => c.id === recommendedConceptId);
    document.getElementById('nextConceptName').textContent = nextObj
        ? `[${nextObj.domain}] ${nextObj.title}`
        : `Konsep #${recommendedConceptId}`;
    document.getElementById('nextConceptReason').textContent = silentPreview
        ? 'Jawab kuis di sebelah kiri untuk memperbarui jalur rekomendasi secara langsung.'
        : rec.reason;
}

function drawLearningChart(history) {
    const canvas = document.getElementById('learningChart');
    const ctx = canvas.getContext('2d');
    const w = canvas.width, h = canvas.height, padL = 44, padR = 20, padY = 30;

    ctx.clearRect(0, 0, w, h);
    ctx.strokeStyle = '#1f293d';
    ctx.fillStyle = '#64748b';
    ctx.font = '11px sans-serif';
    ctx.lineWidth = 1;

    for (let i = 0; i <= 4; i++) {
        const y = padY + ((h - 2 * padY) * i) / 4;
        ctx.beginPath(); ctx.moveTo(padL, y); ctx.lineTo(w - padR, y); ctx.stroke();
        const pctLabel = (100 - i * 25) + '%';
        ctx.fillText(pctLabel, 8, y + 4);
    }

    const maxLoss = Math.max(...history.map(p => p.loss), 0.8);
    const stepX = (w - padL - padR) / Math.max(history.length - 1, 1);

    ctx.strokeStyle = '#f43f5e';
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    history.forEach((p, idx) => {
        const x = padL + idx * stepX;
        const y = h - padY - (p.loss / maxLoss) * (h - 2 * padY);
        idx === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
    });
    ctx.stroke();

    ctx.strokeStyle = '#10b981';
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    history.forEach((p, idx) => {
        const x = padL + idx * stepX;
        const y = h - padY - (p.accuracy / 100) * (h - 2 * padY);
        idx === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
    });
    ctx.stroke();
}

function drawHawkesChart(baseDecay, diffSens, difficulty) {
    const canvas = document.getElementById('hawkesChart');
    const ctx = canvas.getContext('2d');
    const w = canvas.width, h = canvas.height, padL = 44, padR = 20, padY = 30;

    ctx.clearRect(0, 0, w, h);
    ctx.strokeStyle = '#1f293d';
    ctx.fillStyle = '#64748b';
    ctx.font = '11px sans-serif';

    for (let i = 0; i <= 4; i++) {
        const y = padY + ((h - 2 * padY) * i) / 4;
        ctx.beginPath(); ctx.moveTo(padL, y); ctx.lineTo(w - padR, y); ctx.stroke();
        ctx.fillText((100 - i * 25) + '%', 8, y + 4);
    }

    const lambda = baseDecay + diffSens * difficulty;
    ctx.strokeStyle = '#38bdf8';
    ctx.lineWidth = 3;
    ctx.beginPath();

    const maxHours = 72;
    for (let hr = 0; hr <= maxHours; hr++) {
        const retention = Math.exp(-lambda * hr);
        const x = padL + (hr / maxHours) * (w - padL - padR);
        const y = h - padY - retention * (h - 2 * padY);
        hr === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
    }
    ctx.stroke();

    ctx.fillStyle = '#94a3b8';
    ctx.fillText('0 Jam', padL, h - 8);
    ctx.fillText('36 Jam', padL + (w - padL - padR) / 2 - 16, h - 8);
    ctx.fillText('72 Jam', w - 55, h - 8);
}

initApp();
