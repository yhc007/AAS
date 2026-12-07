// AAS Browser Application
class AASBrowser {
    constructor() {
        this.apiBase = window.location.origin;
        this.currentAAS = null;
        this.currentSubmodel = null;

        this.init();
    }

    init() {
        this.bindEvents();
        this.loadDashboard();
    }

    bindEvents() {
        // Navigation
        document.getElementById('refreshBtn').addEventListener('click', () => this.loadAASList());
        document.getElementById('syncUmatiBtn').addEventListener('click', () => this.syncUmati());
        document.getElementById('viewFocasBtn').addEventListener('click', () => this.loadFocasAAS());
        document.getElementById('searchBtn').addEventListener('click', () => this.searchAAS());
        document.getElementById('searchInput').addEventListener('keypress', (e) => {
            if (e.key === 'Enter') this.searchAAS();
        });
        document.getElementById('backBtn').addEventListener('click', () => this.showWelcomePanel());

        // Tabs
        document.querySelectorAll('.tab-btn').forEach(btn => {
            btn.addEventListener('click', (e) => this.switchTab(e.target.dataset.tab));
        });

        // Modal
        document.querySelector('.close').addEventListener('click', () => this.closeModal());
        window.addEventListener('click', (e) => {
            if (e.target === document.getElementById('propertyModal')) {
                this.closeModal();
            }
        });
    }

    switchTab(tabName) {
        // Update tab buttons
        document.querySelectorAll('.tab-btn').forEach(btn => {
            btn.classList.remove('active');
            if (btn.dataset.tab === tabName) {
                btn.classList.add('active');
            }
        });

        // Update tab content
        document.querySelectorAll('.tab-content').forEach(content => {
            content.classList.remove('active');
        });

        const tabContent = document.getElementById(`${tabName}Tab`);
        if (tabContent) {
            tabContent.classList.add('active');

            // Load data when switching tabs
            if (tabName === 'dashboard') {
                this.loadDashboard();
            } else if (tabName === 'registry') {
                this.loadAASList();
            } else if (tabName === 'umati') {
                this.loadUmatiMachines();
            } else if (tabName === 'focas') {
                this.loadFocasAAS();
            }
        }
    }

    async loadAASList() {
        const aasList = document.getElementById('aasList');
        aasList.innerHTML = '<div class="loading"><div class="loading-spinner"></div> Loading AAS instances...</div>';

        try {
            const response = await fetch(`${this.apiBase}/api/aas`);
            if (!response.ok) throw new Error(`HTTP ${response.status}`);

            const data = await response.json();
            this.renderAASList(data);
        } catch (error) {
            console.error('Failed to load AAS list:', error);
            aasList.innerHTML = '<div class="loading">Error loading AAS instances. Please check the server connection.</div>';
        }
    }

    renderAASList(aasList) {
        const container = document.getElementById('aasList');

        if (aasList.length === 0) {
            container.innerHTML = '<div class="loading">No AAS instances found.</div>';
            return;
        }

        container.innerHTML = aasList.map(aas => `
            <div class="aas-item" data-id="${aas.id}" onclick="app.selectAAS('${aas.id}')">
                <h4>${aas.id_short || aas.id}</h4>
                <p>${aas.id}</p>
                <div class="meta">
                    <span><i class="fas fa-plug"></i> ${aas.endpoints?.length || 0} endpoints</span>
                    <span><i class="fas fa-tag"></i> ${aas.asset_kind || 'Instance'}</span>
                </div>
            </div>
        `).join('');
    }

    async selectAAS(aasId) {
        // Update UI
        document.querySelectorAll('.aas-item').forEach(item => {
            item.classList.remove('active');
        });
        document.querySelector(`[data-id="${aasId}"]`).classList.add('active');

        // Load AAS details
        try {
            const response = await fetch(`${this.apiBase}/api/aas/${aasId}`);
            if (!response.ok) throw new Error(`HTTP ${response.status}`);

            const aas = await response.json();
            this.currentAAS = aas;
            this.renderAASDetail(aas);
        } catch (error) {
            console.error('Failed to load AAS details:', error);
            this.showError('Failed to load AAS details');
        }
    }

    renderAASDetail(aas) {
        document.getElementById('welcomePanel').style.display = 'none';
        document.getElementById('aasDetailPanel').style.display = 'block';

        document.getElementById('aasTitle').innerHTML = `<i class="fas fa-cube"></i> ${aas.id_short || aas.id}`;

        const content = document.getElementById('aasContent');
        content.innerHTML = `
            <div class="aas-info">
                <div class="detail-toolbar">
                    <a class="export-btn" href="${this.apiBase}/api/aas/${encodeURIComponent(aas.id)}/aasx" download>
                        <i class="fas fa-file-export"></i> Export AASX
                    </a>
                </div>
                <div class="info-grid">
                    <div class="info-card">
                        <h3><i class="fas fa-info-circle"></i> Basic Information</h3>
                        <div class="info-item">
                            <span class="info-label">ID:</span>
                            <span class="info-value">${aas.id}</span>
                        </div>
                        <div class="info-item">
                            <span class="info-label">ID Short:</span>
                            <span class="info-value">${aas.id_short || 'N/A'}</span>
                        </div>
                        <div class="info-item">
                            <span class="info-label">Asset Kind:</span>
                            <span class="info-value">${aas.asset_kind || 'Instance'}</span>
                        </div>
                        <div class="info-item">
                            <span class="info-label">Global Asset ID:</span>
                            <span class="info-value">${aas.global_asset_id || 'N/A'}</span>
                        </div>
                    </div>

                    <div class="info-card">
                        <h3><i class="fas fa-plug"></i> Endpoints</h3>
                        ${aas.endpoints?.length > 0
                            ? aas.endpoints.map(endpoint => `
                                <div class="info-item">
                                    <span class="info-label">${endpoint.protocol_information?.endpoint_protocol || 'Unknown'}</span>
                                    <span class="info-value">${endpoint.protocol_information?.href || 'N/A'}</span>
                                </div>
                            `).join('')
                            : '<p class="text-muted">No endpoints configured</p>'
                        }
                    </div>
                </div>

                <div class="submodels-section">
                    <h3><i class="fas fa-sitemap"></i> Submodels</h3>
                    <div id="submodelsContainer" class="submodel-grid">
                        <div class="loading"><div class="loading-spinner"></div> Loading submodels...</div>
                    </div>
                </div>
            </div>
        `;

        this.loadSubmodels(aas.id);
    }

    async loadSubmodels(aasId) {
        try {
            const response = await fetch(`${this.apiBase}/api/aas/${aasId}/submodels`);
            if (!response.ok) throw new Error(`HTTP ${response.status}`);

            const submodels = await response.json();
            this.renderSubmodels(submodels);
        } catch (error) {
            console.error('Failed to load submodels:', error);
            document.getElementById('submodelsContainer').innerHTML =
                '<div class="loading">Error loading submodels</div>';
        }
    }

    renderSubmodels(submodels) {
        const container = document.getElementById('submodelsContainer');

        if (submodels.length === 0) {
            container.innerHTML = '<div class="loading">No submodels found</div>';
            return;
        }

        container.innerHTML = submodels.map(submodel => `
            <div class="submodel-card" onclick="app.selectSubmodel('${submodel.id}')">
                <h4>${submodel.id_short || submodel.id}</h4>
                <p>${submodel.id}</p>
                <div class="submodel-meta">
                    <span class="submodel-properties">
                        <i class="fas fa-list"></i> Properties available
                    </span>
                    <span class="badge badge-${submodel.kind?.kind?.toLowerCase() || 'instance'}">
                        ${submodel.kind?.kind || 'Instance'}
                    </span>
                </div>
            </div>
        `).join('');
    }

    async selectSubmodel(submodelId) {
        try {
            const response = await fetch(`${this.apiBase}/api/aas/${this.currentAAS.id}/submodels/${submodelId}`);
            if (!response.ok) throw new Error(`HTTP ${response.status}`);

            const submodel = await response.json();
            this.currentSubmodel = submodel;
            this.renderSubmodelDetail(submodel);
        } catch (error) {
            console.error('Failed to load submodel:', error);
            this.showError('Failed to load submodel details');
        }
    }

    renderSubmodelDetail(submodel) {
        const submodelsSection = document.querySelector('.submodels-section');
        submodelsSection.innerHTML = `
            <div class="properties-section">
                <h3><i class="fas fa-database"></i> ${submodel.id_short || submodel.id}</h3>
                <div class="info-grid">
                    <div class="info-card">
                        <h4>Submodel Information</h4>
                        <div class="info-item">
                            <span class="info-label">ID:</span>
                            <span class="info-value">${submodel.id}</span>
                        </div>
                        <div class="info-item">
                            <span class="info-label">ID Short:</span>
                            <span class="info-value">${submodel.id_short || 'N/A'}</span>
                        </div>
                        <div class="info-item">
                            <span class="info-label">Kind:</span>
                            <span class="info-value">${submodel.kind?.kind || 'Instance'}</span>
                        </div>
                        <div class="info-item">
                            <span class="info-label">Semantic ID:</span>
                            <span class="info-value">${submodel.semantic_id || 'N/A'}</span>
                        </div>
                    </div>
                </div>

                <h4>Properties</h4>
                <div id="propertiesContainer" class="properties-grid">
                    ${submodel.submodel_elements?.map(element => this.renderProperty(element)).join('') || '<p>No properties found</p>'}
                </div>

                <div style="margin-top: 2rem;">
                    <button onclick="app.showSubmodelsList()" class="nav-btn">
                        <i class="fas fa-arrow-left"></i> Back to Submodels
                    </button>
                </div>
            </div>
        `;
    }

    renderProperty(element) {
        let value = element.value;
        if (value && typeof value === 'object') {
            value = JSON.stringify(value, null, 2);
        }

        return `
            <div class="property-item" onclick="app.showPropertyDetail('${element.id_short || element.id}', '${JSON.stringify(element).replace(/"/g, '&quot;')}')">
                <div class="property-info">
                    <h4>${element.id_short || element.id}</h4>
                    <p>${element.id}</p>
                </div>
                <div class="property-value">
                    ${value || 'No value'}
                </div>
            </div>
        `;
    }

    showPropertyDetail(title, elementJson) {
        const element = JSON.parse(elementJson.replace(/&quot;/g, '"'));

        const modal = document.getElementById('propertyModal');
        const modalTitle = document.getElementById('modalTitle');
        const modalBody = document.getElementById('modalBody');

        modalTitle.textContent = `Property: ${title}`;
        modalBody.innerHTML = `
            <div class="info-grid">
                <div class="info-card">
                    <h4>Property Details</h4>
                    <div class="info-item">
                        <span class="info-label">ID:</span>
                        <span class="info-value">${element.id}</span>
                    </div>
                    <div class="info-item">
                        <span class="info-label">ID Short:</span>
                        <span class="info-value">${element.id_short || 'N/A'}</span>
                    </div>
                    <div class="info-item">
                        <span class="info-label">Category:</span>
                        <span class="info-value">${element.category || 'N/A'}</span>
                    </div>
                    <div class="info-item">
                        <span class="info-label">Value Type:</span>
                        <span class="info-value">${element.value_type || 'N/A'}</span>
                    </div>
                </div>

                <div class="info-card">
                    <h4>Value</h4>
                    <pre style="background: #f8fafc; padding: 1rem; border-radius: 0.375rem; font-size: 0.875rem; overflow-x: auto;">${JSON.stringify(element.value, null, 2)}</pre>
                </div>
            </div>
        `;

        modal.style.display = 'block';
    }

    showSubmodelsList() {
        this.renderSubmodels(this.currentAAS.submodels || []);
    }

    searchAAS() {
        const query = document.getElementById('searchInput').value.trim();
        if (!query) {
            this.loadAASList();
            return;
        }

        // For now, just filter the displayed list
        // In a real implementation, this would call a search API endpoint
        const items = document.querySelectorAll('.aas-item');
        items.forEach(item => {
            const text = item.textContent.toLowerCase();
            item.style.display = text.includes(query.toLowerCase()) ? 'block' : 'none';
        });
    }

    showWelcomePanel() {
        document.getElementById('welcomePanel').style.display = 'block';
        document.getElementById('aasDetailPanel').style.display = 'none';
        document.querySelectorAll('.aas-item').forEach(item => {
            item.classList.remove('active');
        });
        this.currentAAS = null;
        this.currentSubmodel = null;
    }

    closeModal() {
        document.getElementById('propertyModal').style.display = 'none';
    }

    showError(message) {
        // Simple error display - could be enhanced with a proper notification system
        alert(`Error: ${message}`);
    }

    // Dashboard functions
    async loadDashboard() {
        const container = document.getElementById('dashboardContent');
        container.innerHTML = '<div class="loading"><div class="loading-spinner"></div> Loading dashboard...</div>';

        try {
            const response = await fetch(`${this.apiBase}/api/dashboard`);
            if (!response.ok) throw new Error(`HTTP ${response.status}`);

            const data = await response.json();
            this.renderDashboard(data);
        } catch (error) {
            console.error('Failed to load dashboard:', error);
            container.innerHTML = '<div class="loading">Error loading dashboard. Please check server connection.</div>';
        }
    }

    renderDashboard(data) {
        const container = document.getElementById('dashboardContent');

        container.innerHTML = `
            ${this.renderDashboardSummary(data.summary)}
            ${this.renderAlerts(data.recent_alerts)}
            ${this.renderQuickAccess(data.assets_by_status)}
        `;
    }

    renderDashboardSummary(summary) {
        return `
            <div class="dashboard-summary">
                <div class="summary-card total">
                    <div class="card-icon"><i class="fas fa-cubes"></i></div>
                    <div class="card-value">${summary.total_assets}</div>
                    <div class="card-label">Total Assets</div>
                </div>
                <div class="summary-card running">
                    <div class="card-icon"><i class="fas fa-play-circle"></i></div>
                    <div class="card-value">${summary.running}</div>
                    <div class="card-label">Running</div>
                </div>
                <div class="summary-card warning">
                    <div class="card-icon"><i class="fas fa-exclamation-triangle"></i></div>
                    <div class="card-value">${summary.warning}</div>
                    <div class="card-label">Warning</div>
                </div>
                <div class="summary-card stopped">
                    <div class="card-icon"><i class="fas fa-stop-circle"></i></div>
                    <div class="card-value">${summary.stopped}</div>
                    <div class="card-label">Stopped</div>
                </div>
            </div>
        `;
    }

    renderAlerts(alerts) {
        if (!alerts || alerts.length === 0) {
            return `
                <div class="alerts-section">
                    <h4><i class="fas fa-bell"></i> Recent Alerts</h4>
                    <div class="alerts-list">
                        <div class="no-alerts">
                            <i class="fas fa-check-circle"></i> No recent alerts
                        </div>
                    </div>
                </div>
            `;
        }

        const alertItems = alerts.map(alert => {
            const iconClass = alert.alert_type === 'error' ? 'fas fa-times-circle' :
                              alert.alert_type === 'warning' ? 'fas fa-exclamation-triangle' :
                              'fas fa-info-circle';
            const timeAgo = this.formatTimeAgo(alert.timestamp);

            return `
                <div class="alert-item ${alert.alert_type}" onclick="app.navigateToMachine('${alert.machine_id}')">
                    <span class="alert-icon"><i class="${iconClass}"></i></span>
                    <div class="alert-content">
                        <div class="alert-machine">${alert.machine_name}</div>
                        <div class="alert-message">${alert.message}</div>
                    </div>
                    <span class="alert-time">${timeAgo}</span>
                </div>
            `;
        }).join('');

        return `
            <div class="alerts-section">
                <h4><i class="fas fa-bell"></i> Recent Alerts</h4>
                <div class="alerts-list">
                    ${alertItems}
                </div>
            </div>
        `;
    }

    renderQuickAccess(assetsByStatus) {
        const warningAssets = assetsByStatus.warning || [];
        const stoppedAssets = assetsByStatus.stopped || [];

        if (warningAssets.length === 0 && stoppedAssets.length === 0) {
            return `
                <div class="quick-access-section">
                    <h4><i class="fas fa-bolt"></i> Quick Access</h4>
                    <div class="no-alerts">
                        <i class="fas fa-thumbs-up"></i> All systems operational
                    </div>
                </div>
            `;
        }

        let html = `<div class="quick-access-section"><h4><i class="fas fa-bolt"></i> Quick Access</h4><div class="status-groups">`;

        if (warningAssets.length > 0) {
            html += `
                <div class="status-group warning">
                    <div class="status-group-header">
                        <i class="fas fa-exclamation-triangle"></i> Warning (${warningAssets.length})
                    </div>
                    <div class="status-group-list">
                        ${warningAssets.map(asset => `
                            <div class="status-group-item" onclick="app.navigateToMachine('${asset.id}')">
                                <span class="machine-name">${asset.name}</span>
                                <span class="machine-id">${asset.id}</span>
                            </div>
                        `).join('')}
                    </div>
                </div>
            `;
        }

        if (stoppedAssets.length > 0) {
            html += `
                <div class="status-group stopped">
                    <div class="status-group-header">
                        <i class="fas fa-stop-circle"></i> Stopped (${stoppedAssets.length})
                    </div>
                    <div class="status-group-list">
                        ${stoppedAssets.map(asset => `
                            <div class="status-group-item" onclick="app.navigateToMachine('${asset.id}')">
                                <span class="machine-name">${asset.name}</span>
                                <span class="machine-id">${asset.id}</span>
                            </div>
                        `).join('')}
                    </div>
                </div>
            `;
        }

        html += `</div></div>`;
        return html;
    }

    navigateToMachine(machineId) {
        // Switch to umati tab and highlight the machine
        this.switchTab('umati');

        // Wait for the tab to load then scroll to the machine
        setTimeout(() => {
            const machineItem = document.querySelector(`#umatiMachinesList [data-id="${machineId}"]`);
            if (machineItem) {
                machineItem.scrollIntoView({ behavior: 'smooth', block: 'center' });
                machineItem.classList.add('active');
                setTimeout(() => machineItem.classList.remove('active'), 2000);
            }
        }, 500);
    }

    formatTimeAgo(timestamp) {
        if (!timestamp) return 'Unknown';

        const date = new Date(timestamp);
        const now = new Date();
        const diffMs = now - date;
        const diffMins = Math.floor(diffMs / 60000);
        const diffHours = Math.floor(diffMs / 3600000);
        const diffDays = Math.floor(diffMs / 86400000);

        if (diffMins < 1) return 'Just now';
        if (diffMins < 60) return `${diffMins}m ago`;
        if (diffHours < 24) return `${diffHours}h ago`;
        if (diffDays < 7) return `${diffDays}d ago`;

        return date.toLocaleDateString();
    }

    // umati functions
    async loadUmatiMachines() {
        const container = document.getElementById('umatiMachinesList');
        container.innerHTML = '<div class="loading"><div class="loading-spinner"></div> Loading umati machines...</div>';

        try {
            const response = await fetch(`${this.apiBase}/umati/machines`);
            const data = await response.json();

            if (!response.ok) {
                // 에러 응답 처리
                container.innerHTML = `<div class="loading">Error: ${data.message || data.error || 'Unknown error'}</div>`;
                return;
            }

            // 성공 응답이지만 에러 메시지가 포함된 경우 (구버전 호환성)
            if (data.error) {
                container.innerHTML = `<div class="loading">${data.message || data.error}</div>`;
                return;
            }

            this.renderUmatiMachines(data);
        } catch (error) {
            console.error('Failed to load umati machines:', error);
            container.innerHTML = '<div class="loading">Error loading umati machines. Please check server connection.</div>';
        }
    }

    renderUmatiMachines(machines) {
        const container = document.getElementById('umatiMachinesList');

        if (machines.length === 0) {
            container.innerHTML = '<div class="loading">No machines found in umati database.</div>';
            return;
        }

        container.innerHTML = machines.map(machine => `
            <div class="aas-item" data-id="${machine.id}">
                <h4>${machine.id}</h4>
                <p>${machine.name}</p>
                <div class="meta">
                    <span><i class="fas fa-cog"></i> ${machine.machine_type || 'N/A'}</span>
                    <span><i class="fas fa-industry"></i> ${machine.manufacturer || 'N/A'}</span>
                </div>
            </div>
        `).join('');
    }

    async syncUmati() {
        const syncBtn = document.getElementById('syncUmatiBtn');
        syncBtn.disabled = true;
        syncBtn.innerHTML = '<i class="fas fa-spinner fa-spin"></i> Syncing...';

        try {
            const response = await fetch(`${this.apiBase}/umati/sync`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({}),
            });

            const result = await response.json();

            if (!response.ok) {
                // 400 Bad Request일 때는 API의 에러 메시지를 표시
                if (response.status === 400 && result.message) {
                    this.showError(result.message);
                } else {
                    throw new Error(`HTTP ${response.status}: ${result.error || 'Unknown error'}`);
                }
                return;
            }

            alert(`Successfully synced ${result.synced_count} machines from umati to focas_db!`);

            // Refresh focas_db AAS list
            this.loadFocasAAS();
        } catch (error) {
            console.error('Failed to sync umati:', error);
            this.showError('Failed to sync umati data. Please check server connection and configuration.');
        } finally {
            syncBtn.disabled = false;
            syncBtn.innerHTML = '<i class="fas fa-sync"></i> Sync umati';
        }
    }

    // focas_db functions
    async loadFocasAAS() {
        const container = document.getElementById('focasAasList');
        container.innerHTML = '<div class="loading"><div class="loading-spinner"></div> Loading focas_db AAS...</div>';

        try {
            const response = await fetch(`${this.apiBase}/focas/aas`);
            const data = await response.json();

            if (!response.ok) {
                // 에러 응답 처리
                container.innerHTML = `<div class="loading">Error: ${data.message || data.error || 'Unknown error'}</div>`;
                return;
            }

            // 성공 응답이지만 에러 메시지가 포함된 경우 (구버전 호환성)
            if (data.error) {
                container.innerHTML = `<div class="loading">${data.message || data.error}</div>`;
                return;
            }

            this.renderFocasAAS(data);
        } catch (error) {
            console.error('Failed to load focas_db AAS:', error);
            container.innerHTML = '<div class="loading">Error loading focas_db AAS. Please check server connection.</div>';
        }
    }

    renderFocasAAS(aasList) {
        const container = document.getElementById('focasAasList');

        if (!aasList || aasList.length === 0) {
            container.innerHTML = '<div class="loading">No AAS found in focas_db. Try syncing from umati first.</div>';
            return;
        }

        try {
            container.innerHTML = aasList.map(aas => {
                const aasId = aas.identification?.id || 'unknown';
                const idShort = aas.id_short || aasId;
                const machineCode = aas.asset_information?.global_asset_id || idShort;
                const assetKind = aas.asset_information?.asset_kind || 'Instance';
                
                return `
                    <div class="aas-item" data-id="${aasId}" onclick="app.selectFocasAAS('${aasId}')">
                        <h4>${machineCode}</h4>
                        <p>${idShort}</p>
                        <div class="meta">
                            <span><i class="fas fa-cube"></i> ${assetKind}</span>
                            <span><i class="fas fa-database"></i> focas_db</span>
                        </div>
                    </div>
                `;
            }).join('');
        } catch (error) {
            console.error('Error rendering focas AAS:', error, aasList);
            container.innerHTML = `<div class="loading">Error rendering AAS list: ${error.message}</div>`;
        }
    }

    async selectFocasAAS(aasId) {
        // Update UI
        document.querySelectorAll('.aas-item').forEach(item => {
            item.classList.remove('active');
        });
        document.querySelector(`[data-id="${aasId}"]`).classList.add('active');

        // Load AAS details from focas_db
        try {
            const response = await fetch(`${this.apiBase}/focas/aas/${aasId}`);
            if (!response.ok) throw new Error(`HTTP ${response.status}`);

            const aas = await response.json();
            this.currentAAS = aas;
            
            // Load submodels from focas_db
            const submodelsResponse = await fetch(`${this.apiBase}/focas/aas/${aasId}/submodels`);
            if (submodelsResponse.ok) {
                const submodels = await submodelsResponse.json();
                aas.submodels = submodels;
            }
            
            this.renderFocasAASDetail(aas);
        } catch (error) {
            console.error('Failed to load focas_db AAS details:', error);
            this.showError('Failed to load AAS details from focas_db');
        }
    }

    renderFocasAASDetail(aas) {
        try {
            document.getElementById('welcomePanel').style.display = 'none';
            document.getElementById('aasDetailPanel').style.display = 'block';

            const aasId = aas.identification?.id || 'unknown';
            const idShort = aas.id_short || aasId;
                const machineCode = aas.asset_information?.global_asset_id || idShort;
            const assetKind = aas.asset_information?.asset_kind || 'N/A';
            const globalAssetId = aas.asset_information?.global_asset_id || 'N/A';

            document.getElementById('aasTitle').innerHTML = `<i class="fas fa-database"></i> ${idShort} (focas_db)`;

            const content = document.getElementById('aasContent');
            content.innerHTML = `
                <div class="aas-info">
                    <div class="detail-toolbar">
                        <a class="export-btn" href="${this.apiBase}/focas/aas/${encodeURIComponent(aasId)}/aasx" download>
                            <i class="fas fa-file-export"></i> Export AASX
                        </a>
                    </div>
                    <div class="info-grid">
                        <div class="info-card">
                            <h3><i class="fas fa-info-circle"></i> Basic Information</h3>
                            <div class="info-item">
                                <span class="info-label">ID:</span>
                                <span class="info-value">${aasId}</span>
                            </div>
                            <div class="info-item">
                                <span class="info-label">ID Short:</span>
                                <span class="info-value">${idShort}</span>
                            </div>
                            <div class="info-item">
                                <span class="info-label">Asset Kind:</span>
                                <span class="info-value">${assetKind}</span>
                            </div>
                            <div class="info-item">
                                <span class="info-label">Global Asset ID:</span>
                                <span class="info-value">${globalAssetId}</span>
                            </div>
                            <div class="info-item">
                                <span class="info-label">Source:</span>
                                <span class="info-value"><i class="fas fa-database"></i> focas_db (from umati)</span>
                            </div>
                        </div>
                    </div>

                    <div class="submodels-section">
                        <h3><i class="fas fa-sitemap"></i> Submodels</h3>
                        <div id="submodelsContainer" class="submodel-grid">
                            ${aas.submodels && aas.submodels.length > 0 
                                ? aas.submodels.map(submodel => {
                                    const subId = submodel.identification?.id || 'unknown';
                                    const subIdShort = submodel.id_short || subId;
                                    const elemCount = submodel.submodel_elements?.length || 0;
                                    
                                    return `
                                        <div class="submodel-card">
                                            <h4>${subIdShort}</h4>
                                            <p>${subId}</p>
                                            <div class="submodel-meta">
                                                <span class="submodel-properties">
                                                    <i class="fas fa-list"></i> ${elemCount} elements
                                                </span>
                                            </div>
                                        </div>
                                    `;
                                }).join('')
                                : '<div class="loading">No submodels found</div>'
                            }
                        </div>
                    </div>
                </div>
            `;
        } catch (error) {
            console.error('Error rendering focas AAS detail:', error, aas);
            const content = document.getElementById('aasContent');
            content.innerHTML = `<div class="loading">Error rendering AAS details: ${error.message}</div>`;
        }
    }
}

// Initialize the application
const app = new AASBrowser();

// Global functions for onclick handlers
window.app = app;
/* Clear cache - Fri 12 Dec 2025 09:30:57 PM KST */
