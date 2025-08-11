// Format timestamps for Lightning invoices
document.addEventListener('DOMContentLoaded', function() {
    const timestampElements = document.querySelectorAll('.timestamp');
    
    timestampElements.forEach(element => {
        const timestamp = parseInt(element.getAttribute('data-timestamp'));
        const expiry = element.getAttribute('data-expiry');
        
        if (expiry) {
            // This is an expiry time element
            const expirySeconds = parseInt(expiry);
            const expiryTimestamp = timestamp + expirySeconds;
            const expiryDate = new Date(expiryTimestamp * 1000);
            const currentTime = Math.floor(Date.now() / 1000);
            const isExpired = currentTime > expiryTimestamp;
            
            element.innerHTML = `
                <div class="time-display">
                    <div class="expiry-status ${isExpired ? 'expired' : 'valid'}">
                        ${isExpired ? '⚠️ EXPIRED' : '✅ VALID'}
                    </div>
                    <div class="utc-time">${expiryDate.toISOString().replace('T', ' ').replace('.000Z', ' UTC')}</div>
                    <div class="seconds-info">${expirySeconds} seconds (${formatDuration(expirySeconds)})</div>
                    ${isExpired ? `<div class="expired-info">Expired ${formatTimeAgo(currentTime - expiryTimestamp)} ago</div>` : 
                                  `<div class="valid-info">Expires in ${formatTimeAgo(expiryTimestamp - currentTime)}</div>`}
                </div>
            `;
        } else {
            // This is a regular timestamp element
            const date = new Date(timestamp * 1000);
            
            element.innerHTML = `
                <div class="time-display">
                    <div class="utc-time">${date.toISOString().replace('T', ' ').replace('.000Z', ' UTC')}</div>
                    <div class="unix-time">Unix: ${timestamp}</div>
                </div>
            `;
        }
    });
});

function formatDuration(seconds) {
    const units = [
        { name: 'day', seconds: 86400 },
        { name: 'hour', seconds: 3600 },
        { name: 'minute', seconds: 60 },
        { name: 'second', seconds: 1 }
    ];
    
    const parts = [];
    let remaining = seconds;
    
    for (const unit of units) {
        const count = Math.floor(remaining / unit.seconds);
        if (count > 0) {
            parts.push(`${count} ${unit.name}${count !== 1 ? 's' : ''}`);
            remaining -= count * unit.seconds;
        }
        if (parts.length >= 2) break; // Show max 2 units
    }
    
    return parts.length > 0 ? parts.join(', ') : '0 seconds';
}

function formatTimeAgo(seconds) {
    const units = [
        { name: 'day', seconds: 86400 },
        { name: 'hour', seconds: 3600 },
        { name: 'minute', seconds: 60 },
        { name: 'second', seconds: 1 }
    ];
    
    for (const unit of units) {
        const count = Math.floor(seconds / unit.seconds);
        if (count > 0) {
            return `${count} ${unit.name}${count !== 1 ? 's' : ''}`;
        }
    }
    
    return 'just now';
}
