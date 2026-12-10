package com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.pdf;

import com.itextpdf.io.image.ImageData;
import com.itextpdf.io.image.ImageDataFactory;
import com.itextpdf.kernel.colors.Color;
import com.itextpdf.kernel.colors.ColorConstants;
import com.itextpdf.kernel.colors.DeviceRgb;
import com.itextpdf.kernel.font.PdfFont;
import com.itextpdf.kernel.geom.PageSize;
import com.itextpdf.kernel.geom.Rectangle;
import com.itextpdf.kernel.pdf.PdfDocument;
import com.itextpdf.kernel.pdf.PdfPage;
import com.itextpdf.kernel.pdf.PdfWriter;
import com.itextpdf.kernel.pdf.canvas.PdfCanvas;
import com.itextpdf.layout.properties.TextAlignment;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;

import java.io.ByteArrayOutputStream;
import java.util.ArrayList;
import java.util.List;

public final class PurchaseInventorySectionPdfRenderer {

    private static final DeviceRgb LIGHT_GRAY = new DeviceRgb(242, 242, 242);
    private static final DeviceRgb HEADER_BG = new DeviceRgb(30, 30, 30);
    private static final DeviceRgb HEADER_TEXT = new DeviceRgb(255, 255, 255);
    private static final DeviceRgb GRID_LINE = new DeviceRgb(220, 220, 220);
    private static final float MARGIN = 30f;
    private static final float ROW_HEIGHT = 15f;
    private static final float FONT_SIZE = 8f;
    private static final int MIN_ROWS_WITH_TITLE = 3;

    public enum LineType {
        TITLE, HEADER, DATA, TOTAL, SPACER
    }

    public record Line(LineType type, String[] values, boolean shaded) {

        public static Line title(String value) {
            return new Line(LineType.TITLE, new String[]{value}, false);
        }

        public static Line header(String[] values) {
            return new Line(LineType.HEADER, values, false);
        }

        public static Line data(String[] values, boolean shaded) {
            return new Line(LineType.DATA, values, shaded);
        }

        public static Line total(String[] values) {
            return new Line(LineType.TOTAL, values, false);
        }

        public static Line spacer() {
            return new Line(LineType.SPACER, new String[]{""}, false);
        }
    }

    private PurchaseInventorySectionPdfRenderer() {
    }

    public static byte[] render(PdfBranding branding, PageSize size,
            String title, String subtitle, float[] weights, List<Line> lines,
            String pageLabel, String ofLabel, PdfFont bold, PdfFont regular) {
        ByteArrayOutputStream output = new ByteArrayOutputStream();
        PdfDocument pdf = new PdfDocument(new PdfWriter(output));
        pdf.setDefaultPageSize(size);

        float contentWidth = size.getWidth() - 2 * MARGIN;
        float[] widths = widths(weights, contentWidth);
        float[] columnX = columnX(widths);
        TextAlignment[] alignments = alignments();

        float firstTableTop = size.getHeight() - MARGIN - 95f;
        float nextTableTop = size.getHeight() - MARGIN - 14f;
        int firstRows = rowsThatFit(firstTableTop, size.getHeight());
        int nextRows = rowsThatFit(nextTableTop, size.getHeight());

        List<List<Line>> pages = paginate(lines, firstRows, nextRows);

        for (int pageNumber = 1; pageNumber <= pages.size(); pageNumber++) {
            PdfPage page = pdf.addNewPage(size);
            PdfCanvas canvas = new PdfCanvas(page);
            boolean first = pageNumber == 1;
            float tableTop = first ? firstTableTop : nextTableTop;
            if (first) {
                drawLogo(canvas, branding, size);
                drawText(canvas, title, bold, 18f, ColorConstants.BLACK,
                        MARGIN + 140f, size.getHeight() - MARGIN - 26f,
                        contentWidth - 140f, TextAlignment.LEFT);
                drawText(canvas, subtitle, regular, 9f,
                        ColorConstants.DARK_GRAY, MARGIN + 140f,
                        size.getHeight() - MARGIN - 42f, contentWidth - 140f,
                        TextAlignment.LEFT);
            }
            float y = tableTop - ROW_HEIGHT;
            for (Line line : pages.get(pageNumber - 1)) {
                drawLine(canvas, line, y, widths, columnX, alignments,
                        contentWidth, bold, regular);
                y -= ROW_HEIGHT;
            }
            drawFooter(canvas, size, pageNumber, pages.size(), regular,
                    pageLabel, ofLabel);
        }
        pdf.close();
        return output.toByteArray();
    }

    private static List<List<Line>> paginate(List<Line> lines, int firstRows,
            int nextRows) {
        List<List<Line>> pages = new ArrayList<>();
        List<Line> current = new ArrayList<>();
        int capacity = firstRows;
        int used = 0;
        for (Line line : lines) {
            boolean full = used >= capacity;
            boolean titleNeedsRoom = line.type() == LineType.TITLE && used > 0
                    && capacity - used < MIN_ROWS_WITH_TITLE;
            if (full || titleNeedsRoom) {
                pages.add(current);
                current = new ArrayList<>();
                capacity = nextRows;
                used = 0;
            }
            current.add(line);
            used++;
        }
        if (!current.isEmpty()) {
            pages.add(current);
        }
        if (pages.isEmpty()) {
            pages.add(new ArrayList<>());
        }
        return pages;
    }

    private static void drawLine(PdfCanvas canvas, Line line, float y,
            float[] widths, float[] columnX, TextAlignment[] alignments,
            float contentWidth, PdfFont bold, PdfFont regular) {
        switch (line.type()) {
            case TITLE -> {
                fill(canvas, y, contentWidth, LIGHT_GRAY);
                drawText(canvas, line.values()[0], bold, 9f,
                        ColorConstants.BLACK, MARGIN + 4f, y + 4.5f,
                        contentWidth - 8f, TextAlignment.LEFT);
                grid(canvas, y, contentWidth);
            }
            case HEADER -> {
                fill(canvas, y, contentWidth, HEADER_BG);
                for (int i = 0; i < line.values().length; i++) {
                    drawText(canvas, line.values()[i], bold, FONT_SIZE,
                            HEADER_TEXT, columnX[i] + 3f, y + 4.5f,
                            widths[i] - 6f, TextAlignment.CENTER);
                }
                grid(canvas, y, contentWidth);
            }
            case DATA, TOTAL -> {
                if (line.type() == LineType.TOTAL || line.shaded()) {
                    fill(canvas, y, contentWidth, LIGHT_GRAY);
                }
                PdfFont font = line.type() == LineType.TOTAL ? bold : regular;
                for (int i = 0; i < line.values().length; i++) {
                    drawText(canvas, line.values()[i], font, FONT_SIZE,
                            ColorConstants.BLACK, columnX[i] + 3f, y + 4.5f,
                            widths[i] - 6f, alignments[i]);
                }
                grid(canvas, y, contentWidth);
            }
            case SPACER -> {
            }
        }
    }

    private static void fill(PdfCanvas canvas, float y, float width,
            Color color) {
        canvas.setFillColor(color);
        canvas.rectangle(MARGIN, y, width, ROW_HEIGHT).fill();
    }

    private static void grid(PdfCanvas canvas, float y, float width) {
        canvas.setStrokeColor(GRID_LINE).setLineWidth(0.3f);
        canvas.moveTo(MARGIN, y).lineTo(MARGIN + width, y).stroke();
    }

    private static TextAlignment[] alignments() {
        return new TextAlignment[]{TextAlignment.LEFT, TextAlignment.RIGHT,
                TextAlignment.RIGHT, TextAlignment.RIGHT, TextAlignment.RIGHT,
                TextAlignment.RIGHT, TextAlignment.RIGHT, TextAlignment.RIGHT};
    }

    private static float[] widths(float[] weights, float total) {
        float sum = 0f;
        for (float weight : weights) {
            sum += weight;
        }
        float[] widths = new float[weights.length];
        for (int i = 0; i < weights.length; i++) {
            widths[i] = weights[i] / sum * total;
        }
        return widths;
    }

    private static float[] columnX(float[] widths) {
        float[] xs = new float[widths.length];
        float x = MARGIN;
        for (int i = 0; i < widths.length; i++) {
            xs[i] = x;
            x += widths[i];
        }
        return xs;
    }

    private static int rowsThatFit(float tableTop, float pageHeight) {
        float available = tableTop - (MARGIN + 20f);
        return Math.max(1, (int) (available / ROW_HEIGHT));
    }

    private static void drawLogo(PdfCanvas canvas, PdfBranding branding,
            PageSize size) {
        byte[] bytes = branding.logoBytes();
        if (bytes == null) {
            return;
        }
        ImageData image = ImageDataFactory.create(bytes);
        float height = 38f;
        float width = Math.min(110f,
                image.getWidth() * height / Math.max(1f, image.getHeight()));
        canvas.addImageFittedIntoRectangle(image,
                new Rectangle(MARGIN, size.getHeight() - MARGIN - height,
                        width, height),
                false);
    }

    private static void drawFooter(PdfCanvas canvas, PageSize size,
            int pageNumber, int totalPages, PdfFont regular, String pageLabel,
            String ofLabel) {
        drawText(canvas, pageLabel + pageNumber + ofLabel + totalPages, regular,
                8f, ColorConstants.GRAY, MARGIN, MARGIN - 16f,
                size.getWidth() - 2 * MARGIN, TextAlignment.CENTER);
    }

    private static void drawText(PdfCanvas canvas, String text, PdfFont font,
            float size, Color color, float x, float y, float maxWidth,
            TextAlignment alignment) {
        String value = text == null ? "" : text;
        value = truncate(value, font, size, Math.max(4f, maxWidth));
        float drawX = x;
        float textWidth = font.getWidth(value, size);
        if (alignment == TextAlignment.RIGHT) {
            drawX = x + maxWidth - textWidth;
        } else if (alignment == TextAlignment.CENTER) {
            drawX = x + (maxWidth - textWidth) / 2f;
        }
        canvas.setFillColor(color == null ? ColorConstants.BLACK : color);
        canvas.beginText().setFontAndSize(font, size).moveText(drawX, y)
                .showText(value).endText();
    }

    private static String truncate(String value, PdfFont font, float size,
            float maxWidth) {
        if (font.getWidth(value, size) <= maxWidth) {
            return value;
        }
        String ellipsis = "…";
        int lo = 0;
        int hi = value.length();
        while (lo < hi) {
            int mid = (lo + hi + 1) / 2;
            if (font.getWidth(value.substring(0, mid) + ellipsis,
                    size) <= maxWidth) {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        return value.substring(0, lo) + ellipsis;
    }
}
