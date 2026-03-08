package org.xyhan98.example;

import org.xyhan98.utils.LibraryUtil;

public class SimpleExample {

    static {
        LibraryUtil.loadLibrary();
    }

    public static native int add(int a, int b);

    public static void main(String[] args) {
        int result = add(1, 2);
        System.out.println("result from Rust is " + result);
    }
}
