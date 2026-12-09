package com.parsun.parsun_api.platform.company.settings.infrastructure.persistence.entities;

import jakarta.persistence.Column;
import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.persistence.Table;
import lombok.Getter;
import lombok.NoArgsConstructor;
import lombok.Setter;
import org.hibernate.annotations.JdbcTypeCode;
import org.hibernate.type.SqlTypes;

import java.time.LocalDateTime;
import java.util.UUID;

@Entity
@Table(name = "company_settings")
@Getter
@Setter
@NoArgsConstructor
public class CompanySettingsEntity {

    @Id
    @Column(name = "company_id", columnDefinition = "BINARY(16)", nullable = false)
    @JdbcTypeCode(SqlTypes.BINARY)
    private UUID companyId;

    @Column(name = "units_enabled", nullable = false)
    private boolean unitsEnabled;

    @Column(name = "sell_by_lot_enabled", nullable = false)
    private boolean sellByLotEnabled;

    @Column(name = "updated_at", nullable = false)
    private LocalDateTime updatedAt;
}
