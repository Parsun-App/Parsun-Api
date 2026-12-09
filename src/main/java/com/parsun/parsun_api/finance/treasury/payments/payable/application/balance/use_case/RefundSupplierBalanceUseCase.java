package com.parsun.parsun_api.finance.treasury.payments.payable.application.balance.use_case;

import com.parsun.parsun_api.finance.treasury.payments.payable.application.dto.response.SupplierBalanceResponse;
import com.parsun.parsun_api.finance.treasury.payments.payable.application.ports.out.SupplierBalanceGateway;
import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityEvent;
import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;
import org.springframework.transaction.annotation.Transactional;

import java.math.BigDecimal;
import java.util.UUID;

public class RefundSupplierBalanceUseCase {

    private final SupplierBalanceGateway balances;
    private final ActivityNotificationRecorder activityNotifications;

    public RefundSupplierBalanceUseCase(SupplierBalanceGateway balances,
            ActivityNotificationRecorder activityNotifications) {
        this.balances = balances;
        this.activityNotifications = activityNotifications != null
                ? activityNotifications
                : ActivityNotificationRecorder.NONE;
    }

    @Transactional
    public SupplierBalanceResponse execute(UUID supplierId, BigDecimal amount,
            UUID paymentMethodId, String notes, UUID actorId,
            String actorName) {
        String description = description(notes,
                "Devolución de saldo a favor de proveedor");
        SupplierBalanceGateway.BalanceMutation mutation = balances
                .registerTransaction(supplierId, "REFUND", "SUPPLIER_BALANCE",
                        null, description, amount.negate(), actorId);
        activityNotifications.record(ActivityEvent.of("FINANCE_TREASURY_PAYABLES",
                "REFUND", "SUPPLIER", supplierId, supplierId.toString(),
                actorId));
        SupplierBalanceGateway.BalanceSnapshot snapshot = mutation.balance();
        return new SupplierBalanceResponse(snapshot.supplierId(),
                snapshot.totalBalance(), snapshot.createdAt(),
                snapshot.updatedAt());
    }

    private String description(String notes, String fallback) {
        return notes == null || notes.isBlank() ? fallback : notes;
    }
}
